use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "mdrun-parser-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mdrun"));
        command
            .current_dir(&self.0)
            .env_clear()
            .env("PATH", "/usr/bin:/bin");
        command
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command().args(args).output().unwrap()
    }

    fn run_native(&self, args: &[&OsStr]) -> Output {
        self.command().args(args).output().unwrap()
    }

    fn stdin(&self, args: &[&str], input: &[u8]) -> Output {
        let mut child = self
            .command()
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        child.wait_with_output().unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mdrun"))
        .args(args)
        .env_clear()
        .output()
        .expect("run standalone mdrun")
}

#[test]
fn absent_or_empty_executable_argument_uses_cli_diagnostics_without_session_forwarding() {
    use std::ffi::CString;
    use std::os::unix::process::CommandExt;

    for absent in [true, false] {
        for session_marker in [false, true] {
            let binary = CString::new(env!("CARGO_BIN_EXE_mdrun")).unwrap();
            let empty = CString::new("").unwrap();
            let marker = CString::new("MDRUN_SESSION=/nonexistent-md-run-session").unwrap();
            let mut command = Command::new(env!("CARGO_BIN_EXE_mdrun"));
            command.env_clear();
            unsafe {
                command.pre_exec(move || {
                    let argv = [
                        if absent {
                            std::ptr::null()
                        } else {
                            empty.as_ptr()
                        },
                        std::ptr::null(),
                    ];
                    let environment = [
                        if session_marker {
                            marker.as_ptr()
                        } else {
                            std::ptr::null()
                        },
                        std::ptr::null(),
                    ];
                    libc::execve(binary.as_ptr(), argv.as_ptr(), environment.as_ptr());
                    Err(std::io::Error::last_os_error())
                });
            }
            let output = command.output().unwrap();
            let diagnostic = String::from_utf8(output.stderr).unwrap();
            assert_eq!(
                output.status.code(),
                Some(2),
                "absent={absent}, session_marker={session_marker}: {diagnostic}"
            );
            assert!(output.stdout.is_empty());
            assert!(diagnostic.contains("Usage:"), "{diagnostic}");
            assert!(!diagnostic.contains("panicked"), "{diagnostic}");
        }
    }
}

#[test]
fn version_identifies_mdrun_without_a_target_runtime() {
    let output = run(&["--version"]);
    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        format!("mdrun {}\n", env!("CARGO_PKG_VERSION")).as_bytes()
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn help_exposes_document_commands_and_global_options() {
    for args in [&["--help"][..], &["-h"], &["help"]] {
        let output = run(args);
        assert!(output.status.success());
        let help = String::from_utf8(output.stdout).unwrap();
        assert!(help.contains("executable Markdown"));
        assert!(help.contains("Usage: mdrun"));
        assert!(help.contains("Commands:"));
        for command in ["init", "note", "exec", "image", "pop", "verify", "extract"] {
            assert!(
                help.lines()
                    .any(|line| line.split_whitespace().next() == Some(command))
            );
        }
        assert!(help.contains("--workdir <DIR>"));
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn offline_guides_match_the_maintained_sources_without_creating_files() {
    let fixture = Fixture::new();
    let release = format!(
        "{}/blob/v{}",
        env!("CARGO_PKG_REPOSITORY"),
        env!("CARGO_PKG_VERSION")
    );
    let documents = include_str!("../../docs/guides/documents.md");
    let sessions = include_str!("../../docs/guides/sessions.md");
    for (topic, source, links) in [
        (
            None,
            include_str!("../../docs/guides/README.md"),
            &[
                ("documents.md", "docs/guides/documents.md"),
                ("sync.md", "docs/guides/sync.md"),
                ("sessions.md", "docs/guides/sessions.md"),
                ("reference.md", "docs/guides/reference.md"),
            ][..],
        ),
        (
            Some("documents"),
            documents,
            &[
                ("../examples/README.md", "docs/examples/README.md"),
                ("../examples/badges.md", "docs/examples/badges.md"),
                ("../examples/reminders.md", "docs/examples/reminders.md"),
                (
                    "../examples/investigation.md",
                    "docs/examples/investigation.md",
                ),
                ("../examples/orders/api.md", "docs/examples/orders/api.md"),
                ("../examples/warm-python.md", "docs/examples/warm-python.md"),
                ("sessions.md", "docs/guides/sessions.md"),
            ],
        ),
        (
            Some("sessions"),
            sessions,
            &[
                ("../examples/warm-python.md", "docs/examples/warm-python.md"),
                ("../PLAN.md", "docs/PLAN.md"),
                ("../../sdk/jvm/README.md", "sdk/jvm/README.md"),
                ("../../sdk/node/README.md", "sdk/node/README.md"),
                ("../../sdk/python/README.md", "sdk/python/README.md"),
                (
                    "../plans/session-protocol.md",
                    "docs/plans/session-protocol.md",
                ),
                ("../sdk-distribution.md", "docs/sdk-distribution.md"),
            ],
        ),
        (
            Some("sync"),
            include_str!("../../docs/guides/sync.md"),
            &[
                ("../../README.md", "README.md"),
                ("../examples/basename.md", "docs/examples/basename.md"),
                ("documents.md", "docs/guides/documents.md"),
                ("showboat-migration.md", "docs/guides/showboat-migration.md"),
                ("verification.md", "docs/guides/verification.md"),
            ],
        ),
        (
            Some("reference"),
            include_str!("../../docs/guides/reference.md"),
            &[],
        ),
    ] {
        let expected = links
            .iter()
            .fold(source.to_owned(), |body, (path, target)| {
                body.replace(&format!("]({path}"), &format!("]({release}/{target}"))
            });
        let mut args = vec!["guide"];
        args.extend(topic);
        let output = fixture.run(&args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, expected.as_bytes());
        assert!(output.stderr.is_empty());
    }
    let invalid = fixture.run(&["guide", "unknown-topic"]);
    assert_eq!(invalid.status.code(), Some(2));
    assert!(invalid.stdout.is_empty());
    assert_eq!(fs::read_dir(&fixture.0).unwrap().count(), 0);
}

#[test]
fn guide_sections_list_maintained_headings_and_return_fenced_source() {
    let fixture = Fixture::new();
    for (topic, beginning, end, index_line) in [
        (
            "documents",
            "## First recording\n",
            "## Write the Markdown yourself\n",
            "first-recording\tFirst recording",
        ),
        (
            "sessions",
            "## Cold route reasons\n",
            "## Version 1 reports\n",
            "cold-route-reasons\tCold route reasons",
        ),
        (
            "sync",
            "## Publish a first example\n",
            "## Catch an outdated explanation\n",
            "publish-a-first-example\tPublish a first example",
        ),
        (
            "reference",
            "## Exit status\n",
            "## Input and output\n",
            "exit-status\tExit status",
        ),
    ] {
        let index = fixture.run(&["guide", topic, "--sections"]);
        assert!(index.status.success(), "{:?}", index.stderr);
        assert!(index.stderr.is_empty());
        let index = String::from_utf8(index.stdout).unwrap();
        assert!(index.lines().any(|line| line == index_line), "{index}");
        let full = fixture.run(&["guide", topic]);
        assert!(full.status.success(), "{:?}", full.stderr);
        let full = String::from_utf8(full.stdout).unwrap();
        // The walkthrough and named-region examples contain fenced level-two headings.
        let titles: Vec<_> = if topic == "documents" {
            vec![
                "First recording",
                "Write the Markdown yourself",
                "Showcase CLI options",
                "Examples by task",
                "Write longer commands",
                "Check changes without overwriting evidence",
                "Correct an entry or add an image",
                "Find, inspect and recreate",
                "Paths and automation",
            ]
        } else if topic == "sync" {
            vec![
                "Publish a first example",
                "Catch an outdated explanation",
                "Choose what readers see",
                "Require a named region",
                "Inspect related pages",
                "Update safely",
                "Adopt this in CI",
            ]
        } else {
            full.lines()
                .filter_map(|line| line.strip_prefix("## "))
                .collect()
        };
        let indexed_titles: Vec<_> = index
            .lines()
            .map(|line| line.split_once('\t').unwrap().1)
            .collect();
        assert_eq!(indexed_titles, titles, "{topic}");
        let section = fixture.run(&[
            "guide",
            topic,
            "--section",
            index_line.split_once('\t').unwrap().0,
        ]);
        assert!(section.status.success(), "{:?}", section.stderr);
        assert!(section.stderr.is_empty());
        let section = String::from_utf8(section.stdout).unwrap();
        let expected = &full[full.find(beginning).unwrap()..full.find(end).unwrap()];
        if topic == "sessions" {
            assert!(section.starts_with(expected));
            assert!(section[expected.len()..].contains("--section context-and-ownership-limits"));
        } else {
            assert_eq!(section, expected);
        }
    }
    let preparation = fixture.run(&["guide", "sessions", "--section", "what-you-prepare"]);
    assert!(preparation.status.success(), "{:?}", preparation.stderr);
    let preparation = String::from_utf8(preparation.stdout).unwrap();
    for target in [
        "sdk/jvm/README.md",
        "sdk/node/README.md",
        "sdk/python/README.md",
        "docs/sdk-distribution.md",
        "docs/plans/session-protocol.md#binding-manifest",
    ] {
        assert!(
            preparation.contains(&format!(
                "{}/blob/v{}/{target}",
                env!("CARGO_PKG_REPOSITORY"),
                env!("CARGO_PKG_VERSION")
            )),
            "{target}"
        );
    }
    assert!(preparation.contains("\"worker_argv\""));
    assert_eq!(fs::read_dir(&fixture.0).unwrap().count(), 0);
}

#[test]
fn guide_sections_report_valid_identifiers_and_reject_invalid_flag_combinations() {
    let fixture = Fixture::new();
    let missing = fixture.run(&["guide", "sessions", "--section", "nonexistent"]);
    assert!(!missing.status.success());
    assert!(missing.stdout.is_empty());
    let error = String::from_utf8(missing.stderr).unwrap();
    for part in [
        "nonexistent",
        "what-you-prepare",
        "cold-route-reasons",
        "version-1-reports",
    ] {
        assert!(error.contains(part), "{error}");
    }
    for args in [
        vec!["guide", "--section", "cold-route-reasons"],
        vec!["guide", "--sections"],
        vec![
            "guide",
            "sessions",
            "--sections",
            "--section",
            "what-you-prepare",
        ],
    ] {
        let output = fixture.run(&args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty());
    }
    assert_eq!(fs::read_dir(&fixture.0).unwrap().count(), 0);
}

#[test]
fn short_help_stays_compact_while_long_help_supplies_a_working_recipe() {
    let short = run(&["-h"]);
    let long = run(&["--help"]);
    assert!(short.status.success() && long.status.success());
    let short = String::from_utf8(short.stdout).unwrap();
    let long = String::from_utf8(long.stdout).unwrap();
    assert!(short.len() < long.len());
    assert!(!short.contains("basename"));
    assert!(short.lines().count() <= 24);
    assert!(long.lines().all(|line| line.len() <= 80));
    assert!(long.contains("basename /reports/sales.csv .csv"));
    assert!(long.contains("mdrun guide TOPIC --sections"));
    assert!(long.contains("mdrun guide TOPIC --section ID"));
    assert!(long.contains("mdrun verify demo.md"));
    assert!(!long.contains("__custodian"));
    assert!(!long.contains("__anchor"));
}

#[test]
fn root_help_identifies_warm_sessions_before_the_examples() {
    for args in [&["-h"][..], &["--help"], &["help"]] {
        let help = String::from_utf8(run(args).stdout).unwrap();
        let summary = help
            .lines()
            .find(|line| line.trim_start().starts_with("session "))
            .unwrap();
        for term in ["Python", "JVM", "Node", "warm", "SDK", "adapter"] {
            assert!(summary.contains(term), "{args:?} missing {term}: {summary}");
        }
    }
}

#[test]
fn warm_help_leads_from_recording_and_replay_to_offline_setup() {
    let guide = "mdrun guide sessions --section warm-execution";
    for args in [
        &["--help"][..],
        &["exec", "--help"],
        &["verify", "--help"],
        &["session", "--help"],
    ] {
        let help = String::from_utf8(run(args).stdout).unwrap();
        assert!(help.contains("SDK"), "{args:?} missing SDK requirement");
        assert!(help.contains(guide), "{args:?} missing {guide}");
        if args == ["--help"] || args == ["exec", "--help"] {
            assert!(help.contains("no SDK by default"), "{args:?}");
            assert!(help.contains("opt in"), "{args:?}");
            assert!(help.contains("ask the user before recording"), "{args:?}");
        }
    }
    let section = run(&guide.split_whitespace().skip(1).collect::<Vec<_>>());
    assert!(section.status.success(), "{:?}", section.stderr);
    let section = String::from_utf8(section.stdout).unwrap();
    for term in [
        "adapter",
        "ask the user before recording",
        "sdk/python/README.md",
        "sdk/jvm/README.md",
        "sdk/node/README.md",
        "mdrun guide sessions --section what-you-prepare",
        "mdrun session --binding",
        "mdrun verify",
        "--require-warm",
        "warm_calls",
        "worker_starts",
    ] {
        assert!(section.contains(term), "missing {term}: {section}");
    }
}

#[test]
fn verify_help_separates_binding_options_from_ordinary_replay() {
    for flag in ["-h", "--help"] {
        let help = String::from_utf8(run(&["verify", flag]).stdout).unwrap();
        let (ordinary, managed) = help
            .split_once("Managed execution")
            .expect("missing managed options");
        assert!(ordinary.contains("--output") && ordinary.contains("--workdir"));
        assert!(managed.contains("requires --binding"));
        for option in ["--mode", "--report", "--trace", "--require-warm"] {
            assert!(managed.contains(option), "{help}");
        }
    }
}

fn run_authoring_recipe(fixture: &Fixture, recipe: &str) -> Output {
    fs::create_dir(fixture.0.join("bin")).unwrap();
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_mdrun"), fixture.0.join("bin/mdrun")).unwrap();
    Command::new("/bin/sh")
        .args(["-eu", "-c", recipe])
        .current_dir(&fixture.0)
        .env_clear()
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", fixture.0.join("bin").display()),
        )
        .output()
        .unwrap()
}

#[test]
fn showcase_guide_records_explained_option_comparisons_under_headings() {
    let fixture = Fixture::new();
    for args in [&["--help"][..], &["init", "--help"], &["note", "--help"]] {
        let help = String::from_utf8(run(args).stdout).unwrap();
        assert!(
            help.contains("mdrun guide documents --section showcase-cli-options"),
            "{args:?}"
        );
    }
    let section = fixture.run(&["guide", "documents", "--section", "showcase-cli-options"]);
    assert!(section.status.success());
    let text = String::from_utf8(section.stdout).unwrap();
    let recipe = fenced_fragment(&text, "```sh");
    let output = run_authoring_recipe(&fixture, recipe);
    assert!(output.status.success(), "{:?}", output.stderr);
    assert_eq!(output.stdout, b"20\n3\n3\n3\n3\n20\n3\n20\n");
    let recorded = fs::read_to_string(fixture.0.join("walkthrough.md")).unwrap();
    let body = recorded.splitn(3, "\n\n").nth(2).unwrap();
    assert_eq!(
        body,
        format!("{}\n", fenced_fragment(&text, "````markdown"))
    );
    assert_eq!(body.matches("## ").count(), 3);
    assert!(fixture.run(&["verify", "walkthrough.md"]).status.success());
}

#[test]
fn root_help_points_to_worked_examples_by_task() {
    let help = String::from_utf8(run(&["--help"]).stdout).unwrap();
    assert!(help.contains("mdrun guide documents --section examples-by-task"));
    let examples = run(&["guide", "documents", "--section", "examples-by-task"]);
    assert!(examples.status.success());
    let examples = String::from_utf8(examples.stdout).unwrap();
    assert!(examples.contains("mdrun guide documents --section showcase-cli-options"));
    assert!(examples.contains("docs/examples/README.md"));
}

#[test]
fn root_help_recipe_records_output_and_exposes_a_changed_command() {
    let fixture = Fixture::new();
    let help = String::from_utf8(run(&["--help"]).stdout).unwrap();
    let lines: Vec<_> = help
        .lines()
        .filter_map(|line| line.strip_prefix("    mdrun "))
        .map(|line| format!("mdrun {line}"))
        .collect();
    assert_eq!(
        lines.len(),
        4,
        "the quick start must remain one finite recipe"
    );
    let recipe = lines.join("\n");
    assert!(include_str!("../../docs/guides/documents.md").contains(&recipe));
    let output = run_authoring_recipe(&fixture, &recipe);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"sales\n");
    let document = fixture.0.join("demo.md");
    let recorded = fs::read_to_string(&document).unwrap();
    assert!(recorded.contains("```output\nsales\n```"));
    let example = include_str!("../../docs/examples/basename.md");
    // Timestamps and document IDs are unique to each recording.
    assert_eq!(
        recorded.splitn(3, "\n\n").nth(2),
        example.splitn(3, "\n\n").nth(2)
    );
    let matched = fixture.run(&["verify", "demo.md"]);
    assert!(matched.status.success() && matched.stdout.is_empty() && matched.stderr.is_empty());
    assert_eq!(fs::read_to_string(&document).unwrap(), recorded);

    let changed = recorded.replace("sales.csv .csv", "sales.csv");
    fs::write(&document, &changed).unwrap();
    let mismatch = fixture.run(&["verify", "demo.md"]);
    assert_eq!(mismatch.status.code(), Some(1));
    assert_eq!(
        mismatch.stdout,
        b"block 2 (exit 0):\n  expected: sales\n  actual:   sales.csv\n"
    );
    assert_eq!(fs::read_to_string(document).unwrap(), changed);
}

const README: &str = include_str!("../../README.md");

fn readme_fragment(after: &str, fence: &str) -> &'static str {
    let (_, section) = README
        .split_once(after)
        .unwrap_or_else(|| panic!("missing README marker {after:?}"));
    fenced_fragment(section, fence)
}

fn fenced_fragment<'a>(section: &'a str, fence: &str) -> &'a str {
    let marker = fence.trim_end_matches(char::is_alphabetic);
    section
        .split_once(&format!("{fence}\n"))
        .expect("missing opening fence")
        .1
        .split_once(&format!("\n{marker}\n"))
        .expect("missing closing fence")
        .0
}

fn readme_shell(fixture: &Fixture, section: &str, expected_status: i32) -> Output {
    let output = Command::new("/bin/sh")
        .args(["-eu", "-c", readme_fragment(section, "```sh")])
        .current_dir(&fixture.0)
        .env_clear()
        .env("PATH", format!("{}:/usr/bin:/bin", fixture.0.display()))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(expected_status), "{output:?}");
    output
}

const TOUR: &str = include_str!("../../docs/examples/badges.md");
const NOTEBOOK: &str = include_str!("../../docs/examples/reminders.md");

fn readme_fixture() -> Fixture {
    let fixture = Fixture::new();
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_mdrun"), fixture.0.join("mdrun")).unwrap();
    fixture
}

#[test]
fn readme_examples_show_the_retained_commands_and_captures() {
    let published: Vec<_> = README
        .lines()
        .filter_map(|line| line.strip_prefix("<!-- mdrun:include "))
        .filter_map(|spec| spec.split_once(" checksum=").map(|(target, _)| target))
        .collect();
    assert_eq!(
        published,
        [
            "docs/examples/badges.md source",
            "docs/examples/reminders.md#how-much-is-outstanding source",
            "docs/examples/reminders.md#who-should-hear-from-us source",
        ]
    );
    let (title, body) = TOUR.split_once("\n\n").unwrap();
    let (_, content) = body.split_once("\n\n").unwrap();
    assert_eq!(
        format!("{title}\n\n{content}"),
        format!(
            "{}\n",
            readme_fragment("### Demonstrate a CLI feature", "````markdown")
        )
    );
    let excerpt = readme_fragment("## Record a walkthrough", "````markdown");
    assert!(TOUR.starts_with(&format!("{excerpt}\n")));
    let notebook = readme_fragment("### Keep a living notebook", "````markdown");
    assert!(NOTEBOOK.contains(notebook));
    let recipients = readme_fragment("## How much is outstanding?", "````markdown");
    assert!(NOTEBOOK.contains(recipients));
    assert!(recipients.contains("alice@example.org\nmartin@example.org"));
    assert!(NOTEBOOK.contains("```output\n85\n```"));
    assert!(NOTEBOOK.contains("```output\nalice@example.org\nmartin@example.org\n```"));
}

#[test]
fn readme_finds_a_filter_on_the_second_line_without_the_notebook_tools() {
    let fixture = readme_fixture();
    fs::write(fixture.0.join("reminders.md"), NOTEBOOK).unwrap();
    let section = "## Inspect a notebook with mdrun";
    let inventory = readme_shell(&fixture, section, 0);
    assert_eq!(
        inventory.stdout,
        format!("{}\n", readme_fragment(section, "```text")).as_bytes()
    );
    assert!(String::from_utf8_lossy(&inventory.stdout).contains("block 5\t"));
    let preview = readme_shell(&fixture, "mdrun list reminders.md --filter=.email", 0);
    assert_eq!(
        preview.stdout,
        format!(
            "{}\n",
            readme_fragment("mdrun preview reminders.md 5", "````markdown")
        )
        .as_bytes()
    );
    assert!(String::from_utf8_lossy(&preview.stdout).contains("jq -r '.[].email'"));
}

#[test]
#[ignore = "requires sqlite-utils on PATH"]
fn readme_badges_exclude_email_and_detect_a_changed_column() {
    let fixture = readme_fixture();
    let path = std::env::var_os("PATH").unwrap();
    let binary = std::env::split_paths(&path)
        .map(|p| p.join("sqlite-utils"))
        .find(|p| p.is_file())
        .expect("sqlite-utils on PATH");
    std::os::unix::fs::symlink(
        binary.canonicalize().unwrap(),
        fixture.0.join("sqlite-utils"),
    )
    .unwrap();
    readme_shell(&fixture, "#### Try the CLI walkthrough", 0);
    let document = fixture.0.join("badges.md");
    fs::write(&document, TOUR).unwrap();
    let section = "#### Verify the walkthrough";
    let verified = readme_shell(&fixture, section, 0);
    assert!(verified.stdout.is_empty() && verified.stderr.is_empty());
    let changed = TOUR.replace("-c city", "-c email");
    fs::write(&document, &changed).unwrap();
    let mismatch = readme_shell(&fixture, section, 1);
    assert_eq!(
        mismatch.stdout,
        format!("{}\n", readme_fragment(section, "```text")).as_bytes()
    );
    assert_eq!(fs::read_to_string(&document).unwrap(), changed);
    let output = readme_shell(&fixture, "## Record a walkthrough", 0);
    let table = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        table,
        concat!(
            "name    city    email\n------  ------  -----------------\n",
            "Alice   Berlin  alice@example.org\nBob     Paris   bob@example.org\n",
            "name    city\n------  ------\nAlice   Berlin\nBob     Paris\n"
        )
    );
    let recorded = fs::read_to_string(fixture.0.join("recorded.md")).unwrap();
    // Only the timestamp and identifier are specific to each recording.
    assert_eq!(
        recorded.split_once("\n\n").unwrap().0,
        TOUR.split_once("\n\n").unwrap().0
    );
    assert_eq!(
        recorded.splitn(3, "\n\n").nth(2),
        TOUR.splitn(3, "\n\n").nth(2)
    );
}

#[test]
#[ignore = "requires sqlite3 with JSON support and jq on PATH"]
fn readme_notebook_recalculates_both_answers_without_overwriting_the_original() {
    let fixture = Fixture::new();
    let original = fixture.0.join("reminders.md");
    let inputs = fixture.0.join("invoices.sql");
    let sql = include_str!("../../docs/examples/invoices.sql");
    fs::write(&original, NOTEBOOK).unwrap();
    fs::write(&inputs, sql).unwrap();
    let verify = |args: &[&str]| {
        fixture
            .command()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .args(args)
            .output()
            .unwrap()
    };
    let ok = verify(&["verify", "reminders.md"]);
    assert!(
        ok.status.success() && ok.stdout.is_empty() && ok.stderr.is_empty(),
        "{ok:?}"
    );
    fs::write(
        &inputs,
        sql.replace("'martin@example.org', 30, 0", "'martin@example.org', 30, 1"),
    )
    .unwrap();
    let mismatch = verify(&["verify", "reminders.md", "--output", "candidate.md"]);
    assert_eq!(mismatch.status.code(), Some(1));
    assert_eq!(
        mismatch.stdout,
        format!("{}\n", readme_fragment("#### Record a payment", "```text")).as_bytes()
    );
    assert_eq!(fs::read_to_string(original).unwrap(), NOTEBOOK);
    let candidate = fs::read_to_string(fixture.0.join("candidate.md")).unwrap();
    assert_eq!(
        candidate,
        NOTEBOOK
            .replace("\n85\n", "\n55\n")
            .replace("\nmartin@example.org\n", "\n")
    );
    assert!(candidate.contains(readme_fragment("--output candidate.md", "````markdown")));
    assert!(verify(&["verify", "candidate.md"]).status.success());
}

#[test]
fn command_help_uses_each_commands_arguments_and_options() {
    for command in ["init", "note", "exec", "image", "pop", "verify", "extract"] {
        let output = run(&[command, "--help"]);
        assert!(output.status.success());
        let help = String::from_utf8(output.stdout).unwrap();
        assert!(help.contains(&format!("Usage: mdrun {command}")));
        assert!(help.contains("<FILE>"));
        assert!(help.contains("--workdir <DIR>"));
        if command == "verify" {
            assert!(help.contains("--output <FILE>"));
        }
        if command == "extract" {
            assert!(help.contains("--filename <NAME>"));
        }
        assert!(output.stderr.is_empty());
        assert_eq!(run(&["help", command]).stdout, help.as_bytes());
    }
}

#[test]
fn missing_unknown_and_extra_arguments_use_standard_parser_errors_without_effects() {
    let cases: &[&[&str]] = &[
        &[],
        &["unknown"],
        &["--unknown"],
        &["init"],
        &["init", "doc.md"],
        &["exec", "doc.md"],
        &["init", "doc.md", "Title", "extra"],
        &["note", "doc.md", "Text", "extra"],
        &["exec", "doc.md", "sh", ":", "extra"],
        &["image", "doc.md", "source.png", "extra"],
        &["pop", "doc.md", "extra"],
        &["verify", "doc.md", "extra"],
        &["extract", "doc.md", "extra"],
        &["note", "doc.md", "--unknown"],
        &["--workdir"],
        &["verify", "doc.md", "--output"],
        &["extract", "doc.md", "--filename"],
        &["session"],
        &["session", "--binding", "binding.json"],
        &[
            "session",
            "--binding",
            "binding.json",
            "--unknown",
            "--",
            "tool",
        ],
        &[
            "session",
            "--binding",
            "binding.json",
            "--mode",
            "invalid",
            "--",
            "tool",
        ],
        &["verify", "doc.md", "--mode", "cold"],
        &["verify", "doc.md", "--report", "report.json"],
        &["verify", "doc.md", "--require-warm"],
        &["__custodian"],
        &["__anchor", "unexpected"],
    ];
    for args in cases {
        let fixture = Fixture::new();
        let output = fixture.run(args);
        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert!(output.stdout.is_empty(), "args: {args:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        if args.is_empty() {
            assert!(error.contains("Usage: mdrun"), "stderr: {error}");
        } else {
            assert!(
                error.starts_with("error:"),
                "args: {args:?}, stderr: {error}"
            );
            assert!(error.contains("--help"), "args: {args:?}, stderr: {error}");
        }
        assert!(fs::read_dir(&fixture.0).unwrap().next().is_none());
    }
}

#[test]
fn end_of_options_preserves_literal_hyphen_arguments() {
    let fixture = Fixture::new();
    let init = fixture.run(&["init", "--", "-doc.md", "-Title"]);
    assert!(init.status.success(), "{:?}", init.stderr);
    let note = fixture.run(&["note", "--", "-doc.md", "--literal-note"]);
    assert!(note.status.success(), "{:?}", note.stderr);
    let source = fs::read(fixture.0.join("-doc.md")).unwrap();
    assert!(source.starts_with(b"# -Title\n"));
    assert!(source.ends_with(b"\n--literal-note\n"));
}

#[test]
fn command_options_can_precede_file_and_workdir_can_follow_positionals() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.0.join("work")).unwrap();
    fs::write(fixture.0.join("work/marker"), b"selected directory\n").unwrap();
    assert!(fixture.run(&["init", "doc.md", "Title"]).status.success());
    let executed = fixture.run(&["exec", "doc.md", "sh", "cat marker", "--workdir", "work"]);
    assert!(executed.status.success(), "{:?}", executed.stderr);
    assert_eq!(executed.stdout, b"selected directory\n");
    let verified = fixture.run(&[
        "verify",
        "--output",
        "copy.md",
        "doc.md",
        "--workdir",
        "work",
    ]);
    assert!(verified.status.success(), "{:?}", verified.stderr);
    assert_eq!(
        fs::read(fixture.0.join("copy.md")).unwrap(),
        fs::read(fixture.0.join("doc.md")).unwrap()
    );
    let extracted = fixture.run(&["extract", "--filename", "new.md", "doc.md"]);
    assert!(extracted.status.success(), "{:?}", extracted.stderr);
    assert!(
        extracted
            .stdout
            .starts_with(b"mdrun init -- new.md Title\n")
    );
}

#[test]
fn omitted_note_code_and_image_arguments_read_stdin() {
    let fixture = Fixture::new();
    assert!(fixture.run(&["init", "doc.md", "Title"]).status.success());
    let note = fixture.stdin(&["note", "doc.md"], b"From stdin");
    assert!(note.status.success(), "{:?}", note.stderr);
    let executed = fixture.stdin(&["exec", "doc.md", "sh"], b"printf 'stdin code\\n'");
    assert!(executed.status.success(), "{:?}", executed.stderr);
    assert_eq!(executed.stdout, b"stdin code\n");
    fs::write(fixture.0.join("source.png"), b"\x89PNG\r\n\x1a\n").unwrap();
    let image = fixture.stdin(&["image", "doc.md"], b"source.png");
    assert!(image.status.success(), "{:?}", image.stderr);
    let source = fs::read(fixture.0.join("doc.md")).unwrap();
    assert!(
        source
            .windows(b"\nFrom stdin\n".len())
            .any(|part| part == b"\nFrom stdin\n")
    );
    assert!(
        source
            .windows(b"```bash {image}\nsource.png\n```\n".len())
            .any(|part| part == b"```bash {image}\nsource.png\n```\n")
    );
}

#[cfg(unix)]
#[test]
fn native_title_and_note_arguments_keep_non_utf8_bytes() {
    use std::os::unix::ffi::OsStrExt;

    let fixture = Fixture::new();
    let filename = OsStr::new("doc.md");
    let init = fixture.run_native(&[
        OsStr::new("init"),
        filename,
        OsStr::from_bytes(b"Title \xff"),
    ]);
    assert!(init.status.success(), "{:?}", init.stderr);
    let note = fixture.run_native(&[
        OsStr::new("note"),
        filename,
        OsStr::from_bytes(b"Note \xfe"),
    ]);
    assert!(note.status.success(), "{:?}", note.stderr);
    let source = fs::read(fixture.0.join(filename)).unwrap();
    assert!(source.starts_with(b"# Title \xff\n"));
    assert!(source.ends_with(b"\nNote \xfe\n"));
}

#[test]
fn session_guide_documents_host_cold_reason_names() {
    use std::collections::BTreeSet;

    let context = include_str!("../../src/session/context.rs");
    let mut reasons: BTreeSet<_> = context
        .split("return Some(\"")
        .skip(1)
        .map(|literal| literal.split_once('"').unwrap().0)
        .collect();
    let host = include_str!("../../src/session/host.rs");
    assert!(host.contains("Some(\"explicit_cold\")"));
    reasons.insert("explicit_cold");
    let guide = include_str!("../../docs/guides/sessions.md");
    let section = guide
        .split_once("## Cold route reasons\n")
        .expect("the session guide must name report reason keys")
        .1
        .split("\n## ")
        .next()
        .unwrap();
    let documented: BTreeSet<_> = section
        .lines()
        .filter_map(|line| line.strip_prefix("| `"))
        .map(|row| row.split_once('`').unwrap().0)
        .collect();
    assert_eq!(documented, reasons, "document actual cold_reasons keys");
    assert!(!guide.contains("environment_mismatch"));
}
