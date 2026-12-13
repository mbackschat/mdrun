use crate::markdown::{self, Fences};

fn without_metadata(text: &str) -> String {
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
    text.to_owned()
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

pub fn render(raw: &str, id: Option<&str>, literal: bool) -> Result<String, String> {
    let text = without_metadata(&raw.replace("\r\n", "\n"));
    if markdown::lines(&text).any(|(_, line, prose)| prose && super::is_marker(line)) {
        return Err("nested includes are unsupported".into());
    }
    let selected = match id {
        None => &text,
        Some(id) => section(&text, id)?,
    }
    .trim_matches('\n');
    if literal {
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
