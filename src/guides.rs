use std::fmt::Write as _;
use url::Url;

const GUIDE_BASE: &str = concat!(
    env!("CARGO_PKG_REPOSITORY"),
    "/blob/v",
    env!("CARGO_PKG_VERSION"),
    "/docs/guides/"
);

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Topic {
    /// Create, inspect, correct and verify executable Markdown.
    Documents,
    /// Reuse a qualified application and interpret routing and cleanup.
    Sessions,
    /// Exit statuses, streams, paths, environment and remote delivery.
    Reference,
}

fn text(topic: Option<Topic>) -> &'static str {
    match topic {
        None => include_str!("../docs/guides/README.md"),
        Some(Topic::Documents) => include_str!("../docs/guides/documents.md"),
        Some(Topic::Sessions) => include_str!("../docs/guides/sessions.md"),
        Some(Topic::Reference) => include_str!("../docs/guides/reference.md"),
    }
}

pub fn render(
    topic: Option<Topic>,
    index: bool,
    selection: Option<&str>,
) -> Result<String, String> {
    let source = text(topic);
    if !index && selection.is_none() {
        return Ok(with_release_links(source));
    }

    let sections = sections(source);
    if let Some(id) = selection {
        let position = sections
            .iter()
            .position(|section| section.id == id)
            .ok_or_else(|| {
                let valid = sections
                    .iter()
                    .map(|section| section.id.as_str())
                    .collect::<Vec<_>>();
                format!(
                    "unknown guide section {id:?}; valid sections: {}",
                    valid.join(", ")
                )
            })?;
        let start = sections[position].start;
        let end = sections
            .get(position + 1)
            .map_or(source.len(), |section| section.start);
        let mut output = with_release_links(&source[start..end]);
        if matches!(topic, Some(Topic::Sessions)) && id != "context-and-ownership-limits" {
            output.push_str("\nKeep children in their assigned process group. Read `mdrun guide sessions --section context-and-ownership-limits` for ownership and cleanup rules.\n");
        }
        return Ok(output);
    }

    let mut output = String::new();
    for section in sections {
        writeln!(output, "{}\t{}", section.id, section.title).unwrap();
    }
    Ok(output)
}

struct Section<'a> {
    id: String,
    title: &'a str,
    start: usize,
}

fn sections(source: &str) -> Vec<Section<'_>> {
    guide_lines(source)
        .filter_map(|(start, line, prose)| {
            let title = prose.then_some(line)?.strip_prefix("## ")?.trim();
            let id = title
                .to_ascii_lowercase()
                .chars()
                .filter_map(|character| match character {
                    'a'..='z' | '0'..='9' | '-' => Some(character),
                    ' ' => Some('-'),
                    _ => None,
                })
                .collect();
            Some(Section { id, title, start })
        })
        .collect()
}

#[derive(Clone, Copy)]
struct Fence {
    marker: u8,
    width: usize,
}

fn fence_marker(line: &str) -> Option<(Fence, &str)> {
    let indented = line.trim_start_matches(' ');
    let marker = *indented.as_bytes().first()?;
    if line.len() - indented.len() > 3 || !matches!(marker, b'`' | b'~') {
        return None;
    }
    let width = indented.bytes().take_while(|&byte| byte == marker).count();
    (width >= 3).then(|| (Fence { marker, width }, &indented[width..]))
}

fn guide_lines(source: &str) -> impl Iterator<Item = (usize, &str, bool)> {
    source
        .split_inclusive('\n')
        .scan((0, None::<Fence>), |(offset, fence), line| {
            let start = *offset;
            *offset += line.len();
            let was_fenced = fence.is_some();
            if let Some((found, rest)) = fence_marker(line) {
                match *fence {
                    Some(open)
                        if found.marker == open.marker
                            && found.width >= open.width
                            && rest.trim().is_empty() =>
                    {
                        *fence = None;
                    }
                    None if found.marker != b'`' || !rest.contains('`') => *fence = Some(found),
                    _ => {}
                }
            }
            Some((start, line, !was_fenced && fence.is_none()))
        })
}

fn with_release_links(source: &str) -> String {
    let base = Url::parse(GUIDE_BASE).expect("valid repository URL");
    let mut output = String::with_capacity(source.len());
    for (_, line, prose) in guide_lines(source) {
        if prose {
            write_prose_links(line, &base, &mut output);
        } else {
            output.push_str(line);
        }
    }
    output
}

// The maintained guides use simple inline links to repository Markdown pages.
fn write_prose_links(mut line: &str, base: &Url, output: &mut String) {
    while let Some((prefix, remaining)) = line.split_once("](") {
        output.push_str(prefix);
        output.push_str("](");
        let Some((destination, tail)) = remaining.split_once(')') else {
            output.push_str(remaining);
            return;
        };
        let path = destination.split('#').next().unwrap_or_default();
        if path.ends_with(".md")
            && !path.starts_with('/')
            && !path.contains([':', '\\'])
            && !path.contains(char::is_whitespace)
            && let Ok(url) = base.join(destination)
        {
            output.push_str(url.as_str());
        } else {
            output.push_str(destination);
        }
        output.push(')');
        line = tail;
    }
    output.push_str(line);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fenced_headings_and_links_stay_in_the_example() {
        let nested = "````markdown\n```sh\n## Shell comment\n```\n[Sample](sample.md)\n````\n";
        let tilde = "~~~markdown\n## Sample heading\n[Sample](sample.md)\n~~~\n";
        let source =
            format!("## Examples\n{nested}{tilde}\n## Result\n[SDK](../../sdk/jvm/README.md)\n");
        let sections = sections(&source);
        assert_eq!(
            sections
                .iter()
                .map(|section| section.title)
                .collect::<Vec<_>>(),
            ["Examples", "Result"]
        );
        assert_eq!(sections[1].start, source.find("## Result").unwrap());
        assert_eq!(
            with_release_links(&source),
            format!(
                "## Examples\n{nested}{tilde}\n## Result\n[SDK]({}/blob/v{}/sdk/jvm/README.md)\n",
                env!("CARGO_PKG_REPOSITORY"),
                env!("CARGO_PKG_VERSION")
            )
        );
    }
}
