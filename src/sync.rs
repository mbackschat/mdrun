mod excerpt;

use crate::markdown;
use std::collections::HashSet;
use std::fs::{self, Metadata, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

const OPEN: &str = "<!-- mdrun:include ";
const CLOSE: &str = "<!-- /mdrun:include -->";

fn is_marker(line: &str) -> bool {
    line.starts_with("<!-- mdrun:include") || line.starts_with("<!-- /mdrun:include")
}

struct Request<'a> {
    spec: &'a str,
    path: &'a str,
    section: Option<&'a str>,
    literal: bool,
    checksum: Option<&'a str>,
}

impl<'a> Request<'a> {
    fn parse(line: &'a str) -> Result<Self, String> {
        let args = line
            .strip_prefix(OPEN)
            .and_then(|s| s.strip_suffix(" -->"))
            .ok_or("malformed or unexpected include marker")?;
        let (spec, checksum) = match args.rsplit_once(" checksum=") {
            Some((spec, hash)) => (spec, Some(hash)),
            None => (args, None),
        };
        let literal = spec.ends_with(" source");
        let target = spec.strip_suffix(" source").unwrap_or(spec);
        let (path, section) = match target.split_once('#') {
            Some((path, id)) if !id.is_empty() => (path, Some(id)),
            Some(_) => return Err("empty section identifier".into()),
            None => (target, None),
        };
        if path.is_empty()
            || Path::new(path).is_absolute()
            || target.contains(char::is_whitespace)
            || target.contains([':', '<', '>', '\\'])
        {
            return Err("expected a relative local path with optional #section and source".into());
        }
        Ok(Self {
            spec,
            path,
            section,
            literal,
            checksum,
        })
    }

    fn replacement(
        &self,
        parent: &Path,
        targets: &Targets,
        newline: &str,
    ) -> Result<String, String> {
        let path = parent.join(self.path);
        let info = fs::metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if !info.is_file() || targets.contains(&(info.dev(), info.ino())) {
            return Err(format!(
                "{} must be a regular file separate from the pages",
                path.display()
            ));
        }
        let raw = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let content = excerpt::render(&raw, self.section, self.literal)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let body = format!("\n{content}\n\n");
        Ok(format!(
            "{OPEN}{} checksum={} -->\n{body}{CLOSE}",
            self.spec,
            checksum(&body)
        )
        .replace('\n', newline))
    }
}

// FNV-1a detects accidental edits. Normalize checkout line endings before comparing.
fn checksum(body: &str) -> String {
    let hash = body
        .replace("\r\n", "\n")
        .bytes()
        .fold(0xcbf29ce484222325u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        });
    format!("{hash:016x}")
}

type Targets = HashSet<(u64, u64)>;

struct Edit {
    line: usize,
    span: std::ops::Range<usize>,
    replacement: String,
}

fn edits(page: &Path, text: &str, targets: &Targets) -> Result<Vec<Edit>, String> {
    let parent = page.parent().unwrap_or(Path::new(""));
    let mut edits = Vec::new();
    let mut lines = markdown::lines(text).enumerate();
    while let Some((number, (start, line, prose))) = lines.next() {
        if !prose || !is_marker(line) {
            continue;
        }
        let diagnostic = |msg: &str| format!("{}:{}: {msg}", page.display(), number + 1);
        let request = Request::parse(line.trim_end()).map_err(|e| diagnostic(&e))?;
        let newline = if line.ends_with("\r\n") { "\r\n" } else { "\n" };
        let mut last = (start, line);
        if let Some(expected) = request.checksum {
            let (_, (end, close, _)) = lines
                .find(|(_, (_, s, prose))| *prose && is_marker(s))
                .ok_or_else(|| diagnostic("missing closing include marker"))?;
            if close.trim_end() != CLOSE {
                return Err(diagnostic("expected closing include marker"));
            }
            if checksum(&text[start + line.len()..end]) != expected {
                return Err(diagnostic(
                    "generated excerpt was edited; review changes and edit the source",
                ));
            }
            last = (end, close);
        }
        let replacement = request
            .replacement(parent, targets, newline)
            .map_err(|e| diagnostic(&e))?;
        let span = start..last.0 + last.1.trim_end_matches(['\r', '\n']).len();
        if text[span.clone()] != replacement {
            edits.push(Edit {
                line: number + 1,
                span,
                replacement,
            });
        }
    }
    Ok(edits)
}

struct Change<'a> {
    page: &'a Path,
    info: Metadata,
    before: String,
    edits: Vec<Edit>,
}

impl Change<'_> {
    fn show(&self, out: &mut impl Write) -> io::Result<()> {
        for edit in &self.edits {
            let before = &self.before[edit.span.clone()];
            writeln!(out, "{}:{}:", self.page.display(), edit.line)?;
            for (prefix, body) in [('-', before), ('+', &edit.replacement)] {
                for line in body.lines() {
                    writeln!(out, "{prefix}{line}")?;
                }
            }
        }
        Ok(())
    }

    fn publish(&self) -> io::Result<()> {
        let temp = self
            .page
            .with_file_name(format!(".mdrun-{}", uuid::Uuid::new_v4()));
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&temp)?;
        let result = (|| {
            let mut start = 0;
            for edit in &self.edits {
                file.write_all(&self.before.as_bytes()[start..edit.span.start])?;
                file.write_all(edit.replacement.as_bytes())?;
                start = edit.span.end;
            }
            file.write_all(&self.before.as_bytes()[start..])?;
            file.set_permissions(self.info.permissions())?;
            let current = fs::symlink_metadata(self.page)?;
            if (
                current.dev(),
                current.ino(),
                current.mode(),
                current.nlink(),
            ) != (self.info.dev(), self.info.ino(), self.info.mode(), 1)
                || fs::read(self.page)? != self.before.as_bytes()
            {
                return Err(io::Error::other("page changed while syncing"));
            }
            fs::rename(&temp, self.page)
        })();
        if result.is_err() {
            let _ = fs::remove_file(temp);
        }
        result
    }
}

pub fn run(files: &[PathBuf], check: bool) -> Result<i32, String> {
    let mut targets = Targets::new();
    let mut pages = Vec::new();
    for page in files {
        let info = fs::symlink_metadata(page).map_err(|e| format!("{}: {e}", page.display()))?;
        if !info.is_file() || info.nlink() != 1 || !targets.insert((info.dev(), info.ino())) {
            return Err(format!(
                "{}: expected a distinct regular page without hard or symbolic links",
                page.display()
            ));
        }
        pages.push((page, info));
    }
    let mut changes = Vec::new();
    for (page, info) in pages {
        let before = fs::read_to_string(page).map_err(|e| format!("{}: {e}", page.display()))?;
        let edits = edits(page, &before, &targets)?;
        if !edits.is_empty() {
            if !check {
                if info.permissions().readonly() {
                    return Err(format!("{}: read-only page", page.display()));
                }
                OpenOptions::new()
                    .write(true)
                    .open(page)
                    .map_err(|e| format!("{}: {e}", page.display()))?;
            }
            changes.push(Change {
                page,
                info,
                before,
                edits,
            });
        }
    }
    for change in &changes {
        if check {
            change.show(&mut io::stdout().lock())
        } else {
            change.publish()
        }
        .map_err(|e| format!("{}: {e}", change.page.display()))?;
    }
    Ok(i32::from(check && !changes.is_empty()))
}
