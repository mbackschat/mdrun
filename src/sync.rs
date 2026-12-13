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
        pages: &Pages,
        owner: &Metadata,
        newline: &str,
    ) -> Result<String, String> {
        let path = parent.join(self.path);
        let info = fs::metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let identity = (info.dev(), info.ino());
        let independent = pages.read_only
            && matches!(self.selection, Selection::Region(_))
            && identity != (owner.dev(), owner.ino());
        if !info.is_file() || (pages.targets.contains(&identity) && !independent) {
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

struct Pages {
    targets: HashSet<(u64, u64)>,
    read_only: bool,
}

struct Edit {
    line: usize,
    span: std::ops::Range<usize>,
    replacement: String,
}

struct Include<'a> {
    line: usize,
    request: Request<'a>,
    span: std::ops::Range<usize>,
    intact: bool,
    newline: &'static str,
}

fn includes<'a>(page: &Path, text: &'a str, errors: &mut Vec<String>) -> Vec<Include<'a>> {
    let mut found = Vec::new();
    let mut lines = markdown::lines(text).enumerate();
    while let Some((index, (start, line, prose))) = lines.next() {
        if !prose || !is_marker(line) {
            continue;
        }
        let number = index + 1;
        let diagnostic = |msg: &str| format!("{}:{number}: {msg}", page.display());
        let request = match Request::parse(line.trim_end()) {
            Ok(request) => request,
            Err(error) => {
                errors.push(diagnostic(&error));
                continue;
            }
        };
        let mut last = (start, line);
        let mut intact = true;
        if let Some(expected) = request.checksum {
            // Never interpret another directive inside a damaged generated block as a source.
            let mut closed = false;
            for (_, (end, marker, active)) in lines.by_ref() {
                if !active || !is_marker(marker) {
                    continue;
                }
                if marker.trim_end() != CLOSE {
                    errors.push(diagnostic("expected closing include marker"));
                    intact = false;
                    continue;
                }
                if intact && checksum(&text[start + line.len()..end]) != expected {
                    errors.push(diagnostic(
                        "generated excerpt was edited; review changes and edit the source",
                    ));
                    intact = false;
                }
                last = (end, marker);
                closed = true;
                break;
            }
            if !closed {
                errors.push(diagnostic("missing closing include marker"));
                intact = false;
            }
        }
        found.push(Include {
            line: number,
            request,
            span: start..last.0 + last.1.trim_end_matches(['\r', '\n']).len(),
            intact,
            newline: if line.ends_with("\r\n") { "\r\n" } else { "\n" },
        });
    }
    found
}

fn check_requirements(
    page: &Path,
    parent: &Path,
    found: &[Include<'_>],
    required: &[String],
    errors: &mut Vec<String>,
) {
    if required.is_empty() {
        return;
    }
    let sources: Vec<_> = found
        .iter()
        .map(|item| fs::canonicalize(parent.join(item.request.path)).ok())
        .collect();
    let mut missing = false;
    for spec in required {
        let expected = match Request::from_spec(spec, None) {
            Ok(request) => request,
            Err(e) => {
                errors.push(format!(
                    "{}: invalid required include {spec:?}: {e}",
                    page.display()
                ));
                continue;
            }
        };
        let path = match fs::canonicalize(parent.join(expected.path)) {
            Ok(path) => path,
            Err(e) => {
                errors.push(format!(
                    "{}: required include {spec:?}: {e}",
                    page.display()
                ));
                missing = true;
                continue;
            }
        };
        let count = found
            .iter()
            .zip(&sources)
            .filter(|(item, source)| {
                source.as_ref() == Some(&path)
                    && item.request.selection == expected.selection
                    && item.request.literal == expected.literal
            })
            .count();
        if count != 1 {
            errors.push(format!(
                "{}: expected exactly one include {spec:?}, found {count}",
                page.display()
            ));
            missing = true;
        }
    }
    if missing {
        let actual = found
            .iter()
            .map(|item| format!("line {}: {:?}", item.line, item.request.spec))
            .collect::<Vec<_>>();
        let summary = if actual.is_empty() {
            "none".into()
        } else {
            format!("\n  {}", actual.join("\n  "))
        };
        errors.push(format!("{}: active includes: {summary}", page.display()));
    }
}

struct Change<'a> {
    page: &'a Path,
    info: Metadata,
    before: String,
    edits: Vec<Edit>,
}

impl Change<'_> {
    fn inspect(
        &mut self,
        pages: &Pages,
        required: &[String],
        list: bool,
        errors: &mut Vec<String>,
    ) -> io::Result<()> {
        let parent = self.page.parent().unwrap_or(Path::new(""));
        let start = errors.len();
        let found = includes(self.page, &self.before, errors);
        let before_requirements = errors.len();
        check_requirements(self.page, parent, &found, required, errors);
        let requirements_met = errors.len() == before_requirements;
        for Include {
            line,
            request,
            span,
            intact,
            newline,
        } in found
        {
            let current = &self.before[span.clone()];
            let state = if !intact {
                "error"
            } else {
                match request.replacement(parent, pages, &self.info, newline) {
                    Err(e) => {
                        errors.push(format!("{}:{line}: {e}", self.page.display()));
                        "error"
                    }
                    Ok(replacement) if replacement == current => "fresh",
                    Ok(replacement) => {
                        self.edits.push(Edit {
                            line,
                            span,
                            replacement,
                        });
                        if request.checksum.is_none() {
                            "pending"
                        } else {
                            "stale"
                        }
                    }
                }
            };
            if list {
                writeln!(
                    io::stdout().lock(),
                    "{}:{line}: {state} {}",
                    self.page.display(),
                    request.spec
                )?;
            }
        }
        if errors.len() > start && requirements_met && !required.is_empty() {
            errors.push(format!(
                "{}: required: {}",
                self.page.display(),
                required.join(", ")
            ));
        }
        Ok(())
    }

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

pub fn run(files: &[PathBuf], check: bool, list: bool, required: &[String]) -> Result<i32, String> {
    let mut pages = Pages {
        targets: HashSet::new(),
        read_only: check || list,
    };
    let mut inputs = Vec::new();
    let mut errors = Vec::new();
    for page in files {
        match fs::symlink_metadata(page) {
            Ok(info)
                if info.is_file()
                    && info.nlink() == 1
                    && pages.targets.insert((info.dev(), info.ino())) =>
            {
                inputs.push((page, info))
            }
            Ok(_) => errors.push(format!(
                "{}: expected a distinct regular page without hard or symbolic links",
                page.display()
            )),
            Err(e) => errors.push(format!("{}: {e}", page.display())),
        }
    }
    let mut changes = Vec::new();
    let mut stale = false;
    for (page, info) in inputs {
        let before = match fs::read_to_string(page) {
            Ok(text) => text,
            Err(e) => {
                errors.push(format!("{}: {e}", page.display()));
                continue;
            }
        };
        let mut change = Change {
            page,
            info,
            before,
            edits: Vec::new(),
        };
        change
            .inspect(&pages, required, list, &mut errors)
            .map_err(|e| format!("{}: {e}", page.display()))?;
        if change.edits.is_empty() {
            continue;
        }
        stale = true;
        if pages.read_only {
            if !list {
                change
                    .show(&mut io::stdout().lock(), required)
                    .map_err(|e| format!("{}: {e}", page.display()))?;
            }
        } else if change.info.permissions().readonly() {
            errors.push(format!("{}: read-only page", page.display()));
        } else if let Err(e) = OpenOptions::new().write(true).open(page) {
            errors.push(format!("{}: {e}", page.display()));
        } else {
            changes.push(change);
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("\nerror: "));
    }
    for change in changes {
        change
            .publish()
            .map_err(|e| format!("{}: {e}", change.page.display()))?;
    }
    Ok(i32::from(check && stale))
}
