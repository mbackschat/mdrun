mod excerpt;

use crate::markdown;
use similar::{Algorithm, capture_diff_slices, group_diff_ops};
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Selection<'a> {
    Whole,
    Section(&'a str),
    Region(&'a str),
}

fn region_name(name: &str) -> Result<&str, String> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.'))
    {
        return Err(format!("invalid region name {name:?}"));
    }
    Ok(name)
}

struct Request<'a> {
    spec: &'a str,
    path: &'a str,
    selection: Selection<'a>,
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
        Self::from_spec(spec, checksum)
    }

    fn from_spec(spec: &'a str, checksum: Option<&'a str>) -> Result<Self, String> {
        let literal = spec.ends_with(" source");
        let target = spec.strip_suffix(" source").unwrap_or(spec);
        let (target, region) = match target.split_once(" region=") {
            Some((target, name)) => (target, Some(region_name(name)?)),
            None => (target, None),
        };
        let (path, selection) = match (target.split_once('#'), region) {
            (Some(_), Some(_)) => return Err("choose either #section or region=NAME".into()),
            (Some((_, "")), _) => return Err("empty section identifier".into()),
            (Some((path, id)), None) => (path, Selection::Section(id)),
            (None, Some(name)) => (target, Selection::Region(name)),
            (None, None) => (target, Selection::Whole),
        };
        if path.is_empty()
            || Path::new(path).is_absolute()
            || target.contains(char::is_whitespace)
            || target.contains([':', '<', '>', '\\'])
        {
            return Err(
                "expected a relative local path with optional #section or region=NAME and source"
                    .into(),
            );
        }
        Ok(Self {
            spec,
            path,
            selection,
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
        let content = excerpt::render(&raw, self).map_err(|e| format!("{}: {e}", self.spec))?;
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

fn edits(
    page: &Path,
    text: &str,
    targets: &Targets,
    required: &[String],
) -> Result<Vec<Edit>, String> {
    let parent = page.parent().unwrap_or(Path::new(""));
    let resolve = |request: &Request| fs::canonicalize(parent.join(request.path));
    let mut requirements = Vec::new();
    for spec in required {
        let request = Request::from_spec(spec, None)
            .map_err(|e| format!("{}: invalid required include {spec:?}: {e}", page.display()))?;
        let path = resolve(&request)
            .map_err(|e| format!("{}: required include {spec:?}: {e}", page.display()))?;
        requirements.push((request, path, 0));
    }
    let mut edits = Vec::new();
    let mut lines = markdown::lines(text).enumerate();
    while let Some((number, (start, line, prose))) = lines.next() {
        if !prose || !is_marker(line) {
            continue;
        }
        let diagnostic = |msg: &str| {
            let error = format!("{}:{}: {msg}", page.display(), number + 1);
            if required.is_empty() {
                error
            } else {
                format!("{error} (required: {})", required.join(", "))
            }
        };
        let request = Request::parse(line.trim_end()).map_err(|e| diagnostic(&e))?;
        if !requirements.is_empty() {
            let path =
                resolve(&request).map_err(|e| diagnostic(&format!("{}: {e}", request.spec)))?;
            for (expected, source, count) in &mut requirements {
                if path == *source
                    && request.selection == expected.selection
                    && request.literal == expected.literal
                {
                    *count += 1;
                }
            }
        }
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
    for (expected, _, count) in requirements {
        if count != 1 {
            return Err(format!(
                "{}: expected exactly one include {:?}, found {count}",
                page.display(),
                expected.spec
            ));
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
    fn show(&self, out: &mut impl Write, required: &[String]) -> io::Result<()> {
        if !required.is_empty() {
            writeln!(
                out,
                "{}: required: {}",
                self.page.display(),
                required.join(", ")
            )?;
        }
        let (mut old_end, mut new_end) = (0, 0);
        for edit in &self.edits {
            let before: Vec<_> = self.before[edit.span.clone()].split('\n').collect();
            let after: Vec<_> = edit.replacement.split('\n').collect();
            let new_line = new_end + (edit.line - old_end);
            writeln!(out, "{}:{}:", self.page.display(), edit.line)?;
            // Diff each excerpt separately so context cannot expose unrelated page text.
            let ops = capture_diff_slices(Algorithm::Myers, &before, &after);
            for hunk in group_diff_ops(ops, 3) {
                let first = hunk[0];
                let last = hunk[hunk.len() - 1];
                let old = first.old_range().start..last.old_range().end;
                let new = first.new_range().start..last.new_range().end;
                writeln!(
                    out,
                    "@@ -{},{} +{},{} @@",
                    edit.line + old.start,
                    old.len(),
                    new_line + new.start,
                    new.len()
                )?;
                for change in hunk.iter().flat_map(|op| op.iter_changes(&before, &after)) {
                    writeln!(out, "{}{}", change.tag(), change.value())?;
                }
            }
            old_end = edit.line + before.len();
            new_end = new_line + after.len();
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

pub fn run(files: &[PathBuf], check: bool, required: &[String]) -> Result<i32, String> {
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
        let edits = edits(page, &before, &targets, required)?;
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
            change.show(&mut io::stdout().lock(), required)
        } else {
            change.publish()
        }
        .map_err(|e| format!("{}: {e}", change.page.display()))?;
    }
    Ok(i32::from(check && !changes.is_empty()))
}
