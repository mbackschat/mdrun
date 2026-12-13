pub fn section_id(title: &str) -> String {
    title
        .to_ascii_lowercase()
        .chars()
        .filter_map(|character| match character {
            'a'..='z' | '0'..='9' | '-' => Some(character),
            ' ' => Some('-'),
            _ => None,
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

pub fn lines(source: &str) -> impl Iterator<Item = (usize, &str, bool)> {
    source
        .split_inclusive('\n')
        .scan((0, Fences::default()), |(offset, fence), line| {
            let start = *offset;
            *offset += line.len();
            Some((start, line, fence.prose(line)))
        })
}

#[derive(Default)]
pub struct Fences(Option<Fence>);
impl Fences {
    pub fn open(&self) -> bool {
        self.0.is_some()
    }
    pub fn prose(&mut self, line: &str) -> bool {
        let was_fenced = self.0.is_some();
        if let Some((found, rest)) = fence_marker(line) {
            match self.0 {
                Some(open)
                    if found.marker == open.marker
                        && found.width >= open.width
                        && rest.trim_matches([' ', '\t', '\r', '\n']).is_empty() =>
                {
                    self.0 = None;
                }
                None if found.marker != b'`' || !rest.contains('`') => self.0 = Some(found),
                _ => {}
            }
        }
        !was_fenced && self.0.is_none()
    }
}

pub fn atx_heading(line: &[u8]) -> Option<(usize, &[u8])> {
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
        Some((width, prefix.trim_ascii_end()))
    } else {
        Some((width, title))
    }
}
