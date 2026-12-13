use super::{CLOSE, Request, Selection, is_marker};
use crate::markdown::{self, Fences};

fn without_metadata(text: String) -> String {
    let mut lines = text.splitn(5, '\n');
    if let (Some(title), Some(""), Some(date), Some(id), rest) = (
        lines.next(),
        lines.next(),
        lines.next(),
        lines.next(),
        lines.next(),
    ) && title.starts_with("# ")
        && date.starts_with('*')
        && date.ends_with('*')
        && id.ends_with(" -->")
        && ((date.contains(" by mdrun ") && id.starts_with("<!-- mdrun-id: "))
            || (date.contains(" by Showboat ") && id.starts_with("<!-- showboat-id: ")))
    {
        return format!("{title}\n{}", rest.unwrap_or_default());
    }
    text
}

fn section<'a>(text: &'a str, id: &str) -> Result<&'a str, String> {
    let mut start = None;
    let mut end = None;
    for (offset, line, prose) in markdown::lines(text) {
        if !prose {
            continue;
        }
        let Some((level, title)) = markdown::atx_heading(line.trim_end_matches('\n').as_bytes())
        else {
            continue;
        };
        let title = std::str::from_utf8(title).expect("ATX delimiters are ASCII");
        if let Some((_, depth)) = start
            && level <= depth
        {
            end.get_or_insert(offset);
        }
        if markdown::section_id(title.trim()) == id && start.replace((offset, level)).is_some() {
            return Err(format!("ambiguous section #{id}"));
        }
    }
    let (begin, _) = start.ok_or_else(|| format!("unknown section #{id}"))?;
    Ok(&text[begin..end.unwrap_or(text.len())])
}

fn region<'a>(text: &'a str, id: &str, path: &str) -> Result<&'a str, String> {
    let mut open = None;
    let mut selected = None;
    let mut generated = None;
    let conflict = |line| format!("{path}:{line}: include overlaps region {id}");
    for (index, (offset, line, prose)) in markdown::lines(text).enumerate() {
        if !prose {
            continue;
        }
        let marker = line.trim_end();
        if is_marker(marker) {
            let number = index + 1;
            if matches!(open, Some((_, name)) if name == id) {
                return Err(conflict(number));
            }
            if generated.is_some() {
                if marker != CLOSE {
                    return Err(format!("{path}:{number}: expected closing include marker"));
                }
                generated = None;
            } else {
                let request =
                    Request::parse(marker).map_err(|e| format!("{path}:{number}: {e}"))?;
                generated = request.checksum.map(|_| number);
            }
            continue;
        }
        let (closing, rest) = if let Some(rest) = marker.strip_prefix("<!-- mdrun:region") {
            (false, rest)
        } else if let Some(rest) = marker.strip_prefix("<!-- /mdrun:region") {
            (true, rest)
        } else {
            continue;
        };
        let name = rest
            .strip_prefix(' ')
            .and_then(|s| s.strip_suffix(" -->"))
            .ok_or("malformed region marker")?;
        let name = super::region_name(name)?;
        if name == id
            && let Some(number) = generated
        {
            return Err(conflict(number));
        }
        if closing {
            let Some((start, expected)) = open.take() else {
                return Err(format!("unexpected closing region {name}"));
            };
            if expected != name {
                return Err(format!("expected closing region {expected}, found {name}"));
            }
            if name == id && selected.replace(&text[start..offset]).is_some() {
                return Err(format!("duplicate region {id}"));
            }
        } else if open.replace((offset + line.len(), name)).is_some() {
            return Err(format!("nested region {name}"));
        }
    }
    if let Some(number) = generated {
        return Err(format!("{path}:{number}: missing closing include marker"));
    }
    if let Some((_, name)) = open {
        return Err(format!("missing closing region {name}"));
    }
    selected.ok_or_else(|| format!("unknown region {id}"))
}

pub(super) fn render(raw: &str, request: &Request<'_>) -> Result<String, String> {
    let text = raw.replace("\r\n", "\n");
    // Keep original line numbers for region conflicts, including recording headers.
    let text = if matches!(request.selection, Selection::Region(_)) {
        text
    } else {
        if markdown::lines(&text).any(|(_, line, prose)| prose && is_marker(line)) {
            return Err("nested includes are unsupported".into());
        }
        without_metadata(text)
    };
    let selected = match request.selection {
        Selection::Whole => &text,
        Selection::Section(id) => section(&text, id)?,
        Selection::Region(id) => region(&text, id, request.path)?,
    }
    .trim_matches('\n');
    if request.literal {
        let longest = selected
            .split(|c| c != '`')
            .map(str::len)
            .max()
            .unwrap_or(0);
        let fence = "`".repeat(4.max(longest + 1));
        return Ok(format!("{fence}markdown\n{selected}\n{fence}"));
    }
    let mut fences = Fences::default();
    for line in selected.lines() {
        fences.prose(line);
    }
    if fences.open() {
        return Err("unclosed code fence in excerpt".into());
    }
    Ok(selected.to_owned())
}
