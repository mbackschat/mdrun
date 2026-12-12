use crate::document::{BlockKind, Document};
use serde::Serialize;
use serde_json::json;
use std::fmt::Write as _;

const EXCERPT_CHARS: usize = 160;

pub struct Entry {
    file: String,
    block: usize,
    line: usize,
    heading: Option<String>,
    interpreter: String,
    summary: String,
    excerpt: Option<Excerpt>,
}

#[derive(Serialize)]
struct Excerpt {
    line: usize,
    kind: ExcerptKind,
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum ExcerptKind {
    Command,
    Preview,
}

pub fn inventory(
    file: &str,
    document: &Document,
    filter: Option<&str>,
    match_excerpt: bool,
) -> Result<Vec<Entry>, String> {
    let mut entries = Vec::new();
    let mut heading = None;
    let mut line = 1;
    let mut counted = 0;
    for (block, parsed) in document.blocks.iter().enumerate() {
        line += document.source[counted..parsed.span.start]
            .iter()
            .filter(|&&byte| byte == b'\n')
            .count();
        counted = parsed.span.start;
        match &parsed.kind {
            BlockKind::Title { title, .. } => {
                heading = Some(text(title, "title", file)?.to_owned());
            }
            BlockKind::Commentary { text: prose } => {
                if let Some(title) = prose
                    .split(|&byte| byte == b'\n')
                    .rev()
                    .find_map(atx_heading)
                {
                    heading = Some(text(title, "heading", file)?.to_owned());
                }
            }
            BlockKind::Code {
                lang,
                code,
                is_image: false,
            } => {
                let interpreter = text(lang, "interpreter", file)?;
                let command = text(code, "command", file)?;
                let metadata_matches = filter.is_none_or(|query| {
                    file.contains(query)
                        || heading
                            .as_deref()
                            .is_some_and(|title| title.contains(query))
                });
                let command_match = filter
                    .filter(|_| match_excerpt || !metadata_matches)
                    .and_then(|query| command.find(query));
                if !metadata_matches && command_match.is_none() {
                    continue;
                }
                entries.push(Entry {
                    file: file.to_owned(),
                    block,
                    line,
                    heading: heading.clone(),
                    interpreter: interpreter.to_owned(),
                    summary: command.split('\n').next().unwrap_or("").to_owned(),
                    excerpt: if match_excerpt {
                        source_excerpt(command, line, filter.unwrap_or_default(), command_match)
                    } else {
                        None
                    },
                });
            }
            _ => {}
        }
    }
    Ok(entries)
}

fn source_excerpt(
    command: &str,
    fence_line: usize,
    filter: &str,
    matched: Option<usize>,
) -> Option<Excerpt> {
    if let Some(position) = matched.filter(|_| !filter.is_empty()) {
        let prior = &command[..position];
        let line = fence_line + 1 + prior.bytes().filter(|&byte| byte == b'\n').count();
        let line_start = prior.rfind('\n').map_or(0, |previous| previous + 1);
        let text = command[line_start..].split('\n').next().unwrap_or_default();
        let match_end = (position - line_start + filter.len()).min(text.len());
        return Some(Excerpt {
            line,
            kind: ExcerptKind::Command,
            text: bounded_text(text, position - line_start, match_end),
        });
    }
    let (offset, line) = command
        .split('\n')
        .enumerate()
        .find(|(_, line)| !line.trim().is_empty())?;
    Some(Excerpt {
        line: fence_line + 1 + offset,
        kind: ExcerptKind::Preview,
        text: bounded_text(line, 0, 0),
    })
}

fn bounded_text(line: &str, match_start: usize, match_end: usize) -> String {
    let Some((limit, _)) = line.char_indices().nth(EXCERPT_CHARS) else {
        return line.to_owned();
    };
    let start = if match_end >= limit { match_start } else { 0 };
    let mut output = String::new();
    if start > 0 {
        output.push('…');
    }
    let mut characters = line[start..].chars();
    output.extend(
        characters
            .by_ref()
            .take(EXCERPT_CHARS - usize::from(start > 0)),
    );
    if characters.next().is_some() {
        output.pop();
        output.push('…');
    }
    output
}

pub fn render(entries: &[Entry], as_json: bool, match_excerpt: bool) -> Result<Vec<u8>, String> {
    if as_json {
        let values: Vec<_> = entries
            .iter()
            .map(|entry| {
                let mut value = json!({
                    "file": entry.file,
                    "block": entry.block,
                    "line": entry.line,
                    "heading": entry.heading,
                    "interpreter": entry.interpreter,
                    "summary": entry.summary
                });
                if match_excerpt {
                    value["match_excerpt"] = json!(entry.excerpt);
                }
                value
            })
            .collect();
        let mut bytes = serde_json::to_vec(&values).map_err(|error| error.to_string())?;
        bytes.push(b'\n');
        return Ok(bytes);
    }
    let mut rendered = String::new();
    for entry in entries {
        write!(
            rendered,
            "{}:{}\tblock {}\t{}\t{}\t{}",
            readable(&entry.file),
            entry.line,
            entry.block,
            readable(entry.heading.as_deref().unwrap_or("")),
            readable(&entry.interpreter),
            readable(&entry.summary)
        )
        .unwrap();
        if let Some(excerpt) = &entry.excerpt {
            let label = match excerpt.kind {
                ExcerptKind::Command => "match",
                ExcerptKind::Preview => "preview",
            };
            write!(
                rendered,
                "\t{label} line {}\t{}",
                excerpt.line,
                readable(&excerpt.text)
            )
            .unwrap();
        }
        rendered.push('\n');
    }
    Ok(rendered.into_bytes())
}

pub fn preview(document: &Document, block: usize) -> Result<&[u8], String> {
    let parsed = document
        .blocks
        .get(block)
        .ok_or_else(|| format!("block {block} does not exist in the document"))?;
    if !matches!(
        parsed.kind,
        BlockKind::Code {
            is_image: false,
            ..
        }
    ) {
        return Err(format!("block {block} is not executable"));
    }
    Ok(&document.source[parsed.span.clone()])
}

fn text<'a>(bytes: &'a [u8], field: &str, file: &str) -> Result<&'a str, String> {
    std::str::from_utf8(bytes).map_err(|_| format!("{file}: {field} is not valid UTF-8"))
}

fn readable(text: &str) -> String {
    let mut escaped = String::new();
    for character in text.chars() {
        if character.is_control() {
            escaped.extend(character.escape_debug());
        } else {
            escaped.push(character);
        }
    }
    escaped
}

fn atx_heading(line: &[u8]) -> Option<&[u8]> {
    let indentation = line.iter().take_while(|&&byte| byte == b' ').count();
    if indentation > 3 {
        return None;
    }
    let line = &line[indentation..];
    let width = line.iter().take_while(|&&byte| byte == b'#').count();
    if !(1..=6).contains(&width) {
        return None;
    }
    let rest = &line[width..];
    if rest.first().is_some_and(|byte| !b" \t".contains(byte)) {
        return None;
    }
    let title = rest.trim_ascii();
    let closing = title.iter().rev().take_while(|&&byte| byte == b'#').count();
    let prefix = &title[..title.len() - closing];
    if closing > 0 && (prefix.is_empty() || prefix.ends_with(b" ") || prefix.ends_with(b"\t")) {
        Some(prefix.trim_ascii_end())
    } else {
        Some(title)
    }
}
