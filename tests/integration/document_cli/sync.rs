use super::Fixture;
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

fn sync(f: &Fixture, check: bool, code: i32) -> String {
    let mut args = vec!["sync", "page.md"];
    if check {
        args.push("--check");
    }
    let out = f.run(&args);
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn refresh_is_local_read_only_on_check_and_idempotent() {
    let f = Fixture::new();
    let page = f.0.join("page.md");
    let source = f.0.join("demo.md");
    let initial = "Intro  \r\n\r\n<!-- mdrun:include demo.md -->\r\n\r\nFin";
    fs::write(&page, initial).unwrap();
    fs::set_permissions(&page, fs::Permissions::from_mode(0o640)).unwrap();
    fs::write(&source, "Before\n\n```sh\ntouch danger\n```\n").unwrap();
    assert!(sync(&f, true, 1).contains("+Before"));
    assert_eq!(f.read("page.md"), initial.as_bytes());
    assert_eq!(sync(&f, false, 0), "");
    let first = fs::read_to_string(&page).unwrap();
    assert!(first.starts_with("Intro  \r\n\r\n<!-- mdrun:include demo.md checksum="));
    assert!(first.ends_with("\r\n\r\nBefore\r\n\r\n```sh\r\ntouch danger\r\n```\r\n\r\n<!-- /mdrun:include -->\r\n\r\nFin"));
    let metadata = page.metadata().unwrap();
    assert_eq!(metadata.mode() & 0o777, 0o640);
    assert_eq!(sync(&f, true, 0), "");
    sync(&f, false, 0);
    assert_eq!(page.metadata().unwrap().ino(), metadata.ino());
    fs::write(&source, "After").unwrap();
    let diff = sync(&f, true, 1);
    assert!(
        diff.contains("page.md") && diff.contains("-Before") && diff.contains("+After"),
        "{diff}"
    );
    assert_eq!(f.read("page.md"), first.as_bytes());
    sync(&f, false, 0);
    assert!(fs::read_to_string(page).unwrap().contains("\r\nAfter\r\n"));
    assert!(!f.0.join("danger").exists());
}

#[test]
fn relative_sections_metadata_and_fences_are_preserved() {
    let f = Fixture::new();
    fs::create_dir(f.0.join("docs")).unwrap();
    let source = "# Story\n\n*2026-01-02 by Showboat 0.6.1*\n<!-- showboat-id: old -->\n\n## One thing?\n\n````text\n## Two\n<!-- mdrun:include missing -->\n````\n\n### Detail\n\n[image](picture.png)\n\n## Two\n";
    fs::write(f.0.join("guide.md"), source).unwrap();
    let prefix = "~~~md\n<!-- mdrun:include absent -->\n~~~\n\n";
    let page = f.0.join("docs/index.md");
    fs::write(&page, format!("{prefix}<!-- mdrun:include ../guide.md#one-thing source -->\n\n<!-- mdrun:include ../guide.md -->")).unwrap();
    let out = f.run(&["--workdir", "missing", "sync", "docs/index.md"]);
    assert!(out.status.success(), "{out:?}");
    let result = fs::read_to_string(&page).unwrap();
    assert!(result.starts_with(prefix));
    assert!(result.contains("`````markdown\n## One thing?"));
    assert!(result.contains("[image](picture.png)\n`````\n"));
    assert!(result.contains("# Story\n\n## One thing?"));
    assert!(!result.contains("Showboat"));
    assert!(result.ends_with("## Two\n\n<!-- /mdrun:include -->"));
    assert!(
        f.run(&["sync", "--check", "docs/index.md"])
            .status
            .success()
    );
}

#[test]
fn edits_and_damaged_boundaries_never_overwrite_prose() {
    let f = Fixture::new();
    let page = f.0.join("page.md");
    fs::write(&page, "<!-- mdrun:include demo.md -->\n\nTail\n").unwrap();
    fs::write(f.0.join("demo.md"), "Original").unwrap();
    sync(&f, false, 0);
    let valid = fs::read_to_string(&page).unwrap();
    fs::write(f.0.join("demo.md"), "New").unwrap();
    for damaged in [
        valid.replace("Original", "Edited"),
        valid.replace("<!-- /mdrun:include -->", ""),
        valid.replace("Original", "<!-- mdrun:include demo.md -->"),
        valid.replace("checksum=", "check="),
        valid.replace("Original", "Original\n\nHandwritten"),
    ] {
        fs::write(&page, &damaged).unwrap();
        for args in [vec!["sync", "page.md"], vec!["sync", "page.md", "--check"]] {
            let out = f.run(&args);
            assert_eq!(out.status.code(), Some(1), "{out:?}");
            assert!(String::from_utf8_lossy(&out.stderr).contains("page.md:"));
            assert_eq!(f.read("page.md"), damaged.as_bytes());
        }
    }
}

#[test]
fn invalid_requests_fail_before_any_page_is_written() {
    let f = Fixture::new();
    let first = "<!-- mdrun:include demo.md -->\n";
    fs::write(f.0.join("page.md"), first).unwrap();
    fs::write(f.0.join("demo.md"), "## Same\n\n## Same\n").unwrap();
    fs::write(f.0.join("nested.md"), first).unwrap();
    fs::write(f.0.join("broken.md"), "```sh\nopen").unwrap();
    for marker in [
        "<!-- /mdrun:include -->",
        "<!-- mdrun:include -->",
        "<!-- mdrun:include demo.md",
        "<!-- mdrun:include missing.md -->",
        "<!-- mdrun:include demo.md#missing -->",
        "<!-- mdrun:include demo.md#same -->",
        "<!-- mdrun:include nested.md -->",
        "<!-- mdrun:include broken.md -->",
        "<!-- mdrun:include other.md -->",
        "<!-- mdrun:include https://example.org/a.md -->",
        "<!-- mdrun:include /etc/hosts -->",
    ] {
        fs::write(f.0.join("other.md"), marker).unwrap();
        let out = f.run(&["sync", "page.md", "other.md"]);
        assert_eq!(out.status.code(), Some(1), "{marker} {out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("other.md:1"),
            "{out:?}"
        );
        assert_eq!(f.read("page.md"), first.as_bytes());
        assert_eq!(f.read("other.md"), marker.as_bytes());
    }
    symlink("page.md", f.0.join("alias.md")).unwrap();
    for args in [
        vec!["sync", "page.md", "./page.md"],
        vec!["sync", "alias.md"],
        vec!["sync", "page.md", "demo.md"],
    ] {
        assert_eq!(f.run(&args).status.code(), Some(1));
    }
    assert_eq!(f.read("page.md"), first.as_bytes());
}

#[test]
fn section_stops_at_siblings_and_cannot_bypass_nested_include_checks() {
    let f = Fixture::new();
    let page = f.0.join("page.md");
    let source = f.0.join("demo.md");
    let request = "<!-- mdrun:include demo.md#public -->\n";
    for next in ["  ## Private", "##\tPrivate", "##"] {
        fs::write(&source, format!("## Public\nIntro\n{next}\nSecret")).unwrap();
        fs::write(&page, request).unwrap();
        sync(&f, false, 0);
        let result = fs::read_to_string(&page).unwrap();
        assert!(
            result.contains("Intro") && !result.contains("Secret"),
            "{result}"
        );
    }
    for text in [
        "## Public\n\n## Public ##\n",
        "<!-- mdrun:include inner.md -->\n## Public\n## Other\n<!-- /mdrun:include -->",
    ] {
        fs::write(&source, text).unwrap();
        fs::write(&page, request).unwrap();
        assert_eq!(f.run(&["sync", "page.md"]).status.code(), Some(1));
        assert_eq!(f.read("page.md"), request.as_bytes());
    }
}

#[test]
fn checking_multiple_changes_shows_only_stale_regions() {
    let f = Fixture::new();
    fs::write(
        f.0.join("page.md"),
        "<!-- mdrun:include one.md -->\n\nUnrelated text\n\n<!-- mdrun:include two.md -->\n",
    )
    .unwrap();
    fs::write(f.0.join("one.md"), "one").unwrap();
    fs::write(f.0.join("two.md"), "two").unwrap();
    let diff = sync(&f, true, 1);
    assert!(
        diff.contains("+one") && diff.contains("+two") && !diff.contains("Unrelated text"),
        "{diff}"
    );
    assert!(diff.contains("page.md:5:\n@@ -5,1 +9,5 @@"), "{diff}");
    sync(&f, false, 0);
    sync(&f, true, 0);
}

#[test]
fn read_only_pages_can_be_checked_but_never_replaced() {
    let f = Fixture::new();
    let page = f.0.join("page.md");
    let request = "<!-- mdrun:include demo.md -->\n";
    fs::write(&page, request).unwrap();
    fs::write(f.0.join("demo.md"), "New").unwrap();
    fs::set_permissions(&page, fs::Permissions::from_mode(0o444)).unwrap();
    sync(&f, true, 1);
    assert_eq!(f.run(&["sync", "page.md"]).status.code(), Some(1));
    assert_eq!(f.read("page.md"), request.as_bytes());
}

#[test]
fn fenced_instructions_and_mixed_endings_stay_intact() {
    let f = Fixture::new();
    let page = f.0.join("page.md");
    let prefix = "```markdown\n```\u{a0}\n<!-- mdrun:include missing.md -->\n```\n";
    fs::write(&page, format!("{prefix}<!-- mdrun:include demo.md -->\r\n")).unwrap();
    fs::write(f.0.join("demo.md"), "Text").unwrap();
    sync(&f, false, 0);
    let first = fs::read_to_string(&page).unwrap();
    fs::write(&page, first.replace("include -->\r\n", "include -->\n")).unwrap();
    sync(&f, true, 0);
}

#[test]
fn guide_matches_the_published_example_and_exposes_a_stale_explanation() {
    let f = Fixture::new();
    let guide = include_str!("../../../docs/guides/sync.md");
    let source = include_str!("../../../docs/examples/basename.md");
    let request = guide
        .split_once("```markdown\n")
        .unwrap()
        .1
        .split_once("```\n")
        .unwrap()
        .0;
    let generated = guide
        .split_once("````markdown\n")
        .unwrap()
        .1
        .split_once("````\n")
        .unwrap()
        .0;
    fs::write(f.0.join("page.md"), request).unwrap();
    fs::write(f.0.join("basename.md"), source).unwrap();
    sync(&f, false, 0);
    assert_eq!(f.read("page.md"), generated.as_bytes());
    assert!(generated.contains("```output\nsales\n```"));
    let revised = source.replace(
        "Remove the directory and file extension.",
        "Keep just the report name.",
    );
    fs::write(f.0.join("basename.md"), revised).unwrap();
    assert!(f.run(&["verify", "basename.md"]).status.success());
    let diff = sync(&f, true, 1);
    for line in guide
        .split_once("```diff\n")
        .unwrap()
        .1
        .split_once("```\n")
        .unwrap()
        .0
        .lines()
    {
        assert!(diff.lines().any(|actual| actual == line));
    }
    sync(&f, false, 0);
    assert!(
        fs::read_to_string(f.0.join("page.md"))
            .unwrap()
            .contains("\nKeep just the report name.\n")
    );
    sync(&f, true, 0);
}

const REQUIRED: &str = "../guide.md region=intro";
const PAGE: &str = "docs/page.md";
const REQUEST: &str = "Top\n\n<!-- mdrun:include ../guide.md region=intro -->\n\nBottom\n";
const REGION: &str = "<!-- mdrun:region intro -->\n## Overview\n\n```sh\ntouch danger\n```\n<!-- /mdrun:region intro -->\n";
const CHECK: &[&str] = &["sync", "--check", "--require-include", REQUIRED, PAGE];

fn region_fixture() -> Fixture {
    let f = Fixture::new();
    fs::create_dir(f.0.join("docs")).unwrap();
    fs::write(f.0.join(PAGE), REQUEST).unwrap();
    fs::write(f.0.join("guide.md"), format!("{REGION}\nAside")).unwrap();
    f
}

fn refresh(f: &Fixture) -> String {
    let out = f.run(&["sync", PAGE]);
    assert!(out.status.success(), "{out:?}");
    fs::read_to_string(f.0.join(PAGE)).unwrap()
}

fn required_failure(f: &Fixture, args: &[&str], page: &str) -> String {
    let before = f.read(page);
    let out = f.run(args);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(f.read(page), before);
    let message = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(
        message.contains(page) && message.contains(REQUIRED),
        "{message}"
    );
    message
}

#[test]
fn required_region_tracks_content_independently_of_headings_and_surrounding_text() {
    let f = region_fixture();
    let first = refresh(&f);
    assert!(first.starts_with(REQUEST.split_once(" -->").unwrap().0));
    assert!(first.ends_with(
        " -->\n\n## Overview\n\n```sh\ntouch danger\n```\n\n<!-- /mdrun:include -->\n\nBottom\n"
    ));
    assert!(f.run(CHECK).status.success());
    assert_eq!(refresh(&f), first);
    let changed = first.replace("Bottom", "Local");
    fs::write(f.0.join(PAGE), &changed).unwrap();
    fs::write(f.0.join("guide.md"), format!("{REGION}\nOther")).unwrap();
    assert!(f.run(CHECK).status.success());
    assert_eq!(refresh(&f), changed);
    fs::write(f.0.join("guide.md"), REGION.replace("Overview", "Renamed")).unwrap();
    let diff = required_failure(&f, CHECK, PAGE);
    assert!(diff.contains("-## Overview") && diff.contains("+## Renamed"));
    let updated = refresh(&f);
    assert!(updated.ends_with(" -->\n\nLocal\n"));
    assert!(f.run(CHECK).status.success());
    let edited = updated.replace("Renamed", "Local edit");
    fs::write(f.0.join(PAGE), &edited).unwrap();
    assert!(required_failure(&f, CHECK, PAGE).contains("edited"));
    assert_eq!(f.run(&["sync", PAGE]).status.code(), Some(1));
    assert_eq!(f.read(PAGE), edited.as_bytes());
    assert!(!f.0.join("danger").exists());
}

#[test]
fn required_include_counts_only_active_exact_matches_on_each_page() {
    let f = region_fixture();
    fs::write(f.0.join("other.md"), REGION).unwrap();
    fs::write(
        f.0.join("guide.md"),
        format!("{REGION}{}", REGION.replace("intro", "extra")),
    )
    .unwrap();
    for variant in [
        String::new(),
        format!("~~~md\n{REQUEST}~~~\n"),
        REQUEST.replace("guide.md", "other.md"),
        REQUEST.replace("intro", "extra"),
        REQUEST.replace("intro", "intro source"),
        REQUEST.repeat(2),
    ] {
        fs::write(f.0.join(PAGE), variant).unwrap();
        refresh(&f);
        assert!(f.run(&["sync", "--check", PAGE]).status.success());
        required_failure(&f, CHECK, PAGE);
    }
    fs::write(f.0.join(PAGE), REQUEST.replace("../guide", "./../guide")).unwrap();
    refresh(&f);
    assert!(f.run(CHECK).status.success());
    let second = "docs/second.md";
    fs::write(f.0.join(second), "No copy").unwrap();
    required_failure(&f, &[CHECK, &[second]].concat(), second);
    fs::write(
        f.0.join(PAGE),
        format!("{REQUEST}\n<!-- mdrun:include ../other.md -->\n"),
    )
    .unwrap();
    refresh(&f);
    fs::write(f.0.join("other.md"), "New").unwrap();
    assert!(required_failure(&f, CHECK, PAGE).contains("+New"));
    fs::write(f.0.join(PAGE), REQUEST.replace("guide.md", "missing.md")).unwrap();
    assert!(required_failure(&f, CHECK, PAGE).contains("missing.md"));
    assert_eq!(
        f.run(&["sync", PAGE, "--require-include", REQUIRED])
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn bad_region_boundaries_leave_the_last_good_copy_intact() {
    let f = region_fixture();
    let good = refresh(&f);
    let open = "<!-- mdrun:region intro -->";
    let close = "<!-- /mdrun:region intro -->";
    let examples = format!("````md\n{REGION}````\n~~~\n{close}\n~~~\n");
    fs::write(f.0.join("guide.md"), format!("{examples}{REGION}")).unwrap();
    assert!(f.run(CHECK).status.success());
    for invalid in [
        examples,
        REGION.replace(open, ""),
        REGION.replace(close, ""),
        REGION.repeat(2),
        format!("{close}\n{open}"),
        REGION.replace(close, "<!-- /mdrun:region wrong -->"),
        format!("{open}\n{REGION}{close}"),
    ] {
        fs::write(f.0.join("guide.md"), invalid).unwrap();
        required_failure(&f, CHECK, PAGE);
        let output = f.run(&["sync", PAGE]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(
            message.contains("guide.md") && message.contains("intro"),
            "{message}"
        );
        assert_eq!(f.read(PAGE), good.as_bytes());
    }
}

#[test]
fn repeated_requirements_check_sections_literal_regions_and_other_includes() {
    let f = region_fixture();
    fs::write(f.0.join("title.md"), "## About\n\nText").unwrap();
    let literal = "../guide.md region=intro source";
    let heading = "../title.md#about";
    let args = [
        "sync",
        "--check",
        "--require-include",
        literal,
        "--require-include",
        heading,
        PAGE,
    ];
    fs::write(
        f.0.join(PAGE),
        format!("<!-- mdrun:include {literal} -->\n\n<!-- mdrun:include {heading} -->"),
    )
    .unwrap();
    let first = refresh(&f);
    assert!(first.contains("````markdown\n## Overview") && first.contains("## About\n\nText"));
    assert!(f.run(&args).status.success());
    fs::write(
        f.0.join(PAGE),
        first.split_once("<!-- /mdrun:include -->").unwrap().1,
    )
    .unwrap();
    let out = f.run(&args);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains(literal));
    for spec in [
        "../guide.md#overview region=intro",
        "../guide.md region=",
        "../guide.md region=intro extra",
        "../guide.md checksum=fake",
    ] {
        assert_eq!(
            f.run(&["sync", PAGE, "--check", "--require-include", spec])
                .status
                .code(),
            Some(1)
        );
    }
}

#[test]
fn sync_guide_region_example_publishes_the_displayed_bytes() {
    let f = Fixture::new();
    let example = include_str!("../../../docs/guides/sync.md")
        .split_once("## Require a named region\n")
        .unwrap()
        .1;
    let mut fragments = example
        .split("```markdown\n")
        .skip(1)
        .map(|s| s.split_once("```\n").unwrap().0);
    fs::create_dir(f.0.join("addon")).unwrap();
    fs::write(f.0.join("guide.md"), fragments.next().unwrap()).unwrap();
    fs::write(f.0.join("addon/README.md"), fragments.next().unwrap()).unwrap();
    assert!(f.run(&["sync", "addon/README.md"]).status.success());
    assert_eq!(
        f.read("addon/README.md"),
        fragments.next().unwrap().as_bytes()
    );
    let listing = f.run(&["sync", "--list", "guide.md", "addon/README.md"]);
    assert!(listing.status.success());
    assert_eq!(
        listing.stdout,
        b"addon/README.md:1: fresh ../guide.md region=intro\n"
    );
    assert!(example.contains(&format!(
        "```output\n{}```",
        String::from_utf8(listing.stdout).unwrap()
    )));
    assert!(
        f.run(&[
            "sync",
            "--check",
            "--require-include",
            REQUIRED,
            "addon/README.md"
        ])
        .status
        .success()
    );
}

#[test]
fn named_region_is_independent_of_other_includes_in_its_source() {
    let f = region_fixture();
    let original = refresh(&f);
    let include = "<!-- mdrun:include other.md -->\n";
    for source in [format!("{include}{REGION}"), format!("{REGION}{include}")] {
        fs::write(f.0.join("guide.md"), source).unwrap();
        assert!(f.run(CHECK).status.success());
        fs::write(f.0.join("other.md"), "First").unwrap();
        assert!(f.run(&["sync", "guide.md"]).status.success());
        fs::write(f.0.join("other.md"), "Changed").unwrap();
        assert_eq!(
            f.run(&["sync", "--check", "guide.md"]).status.code(),
            Some(1)
        );
        assert!(f.run(CHECK).status.success());
        assert_eq!(refresh(&f), original);
    }
    let source = fs::read_to_string(f.0.join("guide.md")).unwrap();
    fs::write(f.0.join("guide.md"), source.replace("Overview", "Renamed")).unwrap();
    assert!(required_failure(&f, CHECK, PAGE).contains("+## Renamed"));
    assert!(refresh(&f).contains("## Renamed"));
    assert!(f.run(CHECK).status.success());
    for spec in ["../guide.md", "../guide.md#renamed"] {
        fs::write(f.0.join(PAGE), REQUEST.replace(REQUIRED, spec)).unwrap();
        assert_eq!(f.run(&["sync", PAGE]).status.code(), Some(1));
    }
}

#[test]
fn region_rejects_overlaps_at_the_source_line_and_ignores_fenced_includes() {
    let f = region_fixture();
    let directive = "<!-- mdrun:include other.md -->";
    let generated = "<!-- mdrun:include other.md checksum=0123456789abcdef -->";
    let end = "<!-- /mdrun:include -->";
    let fenced = format!("~~~md\n{directive}\n~~~\n```\n{generated}\n{end}\n```");
    fs::write(f.0.join("guide.md"), REGION.replace("## Overview", &fenced)).unwrap();
    let good = refresh(&f);
    assert!(good.contains(&fenced));
    assert!(f.run(CHECK).status.success());
    for (source, line) in [
        (REGION.replace("## Overview", directive), 2),
        (
            REGION.replace("## Overview", &format!("{generated}\nText\n{end}")),
            2,
        ),
        (format!("{generated}\n{REGION}{end}"), 1),
        (format!("{generated}\n{REGION}"), 1),
        (REGION.replace("## Overview", end), 2),
        (
            format!(
                "# Title\n\n*date by mdrun 1*\n<!-- mdrun-id: 1 -->\n{generated}\n{REGION}{end}"
            ),
            5,
        ),
    ] {
        fs::write(f.0.join("guide.md"), source).unwrap();
        let error = required_failure(&f, CHECK, PAGE);
        assert!(
            error.contains(&format!("guide.md:{line}")) && error.contains("include"),
            "{error}"
        );
        assert_eq!(f.run(&["sync", PAGE]).status.code(), Some(1));
        assert_eq!(f.read(PAGE), good.as_bytes());
    }
}

#[test]
fn stale_diff_shows_adjacent_replacements_and_only_nearby_context() {
    let f = region_fixture();
    let body = (1..=70)
        .map(|n| format!("Paragraph {n}\n"))
        .collect::<String>();
    let source = REGION.replace("```sh\ntouch danger\n```\n", &body);
    fs::write(f.0.join("guide.md"), &source).unwrap();
    refresh(&f);
    fs::write(f.0.join("guide.md"), source.replace("Overview", "Renamed")).unwrap();
    let diff = required_failure(&f, CHECK, PAGE);
    assert!(
        diff.contains("docs/page.md:3:") && diff.contains("@@ -3,6 +3,6 @@"),
        "{diff}"
    );
    assert!(diff.contains("-## Overview\n+## Renamed\n"), "{diff}");
    assert_eq!(diff.matches(" Paragraph 1\n").count(), 1);
    assert!(!diff.contains("Paragraph 4"), "{diff}");
    assert!(diff.lines().count() < 16);

    let revised = source
        .replace("Paragraph 35\n", "Extra\nParagraph 35\n")
        .replace("Paragraph 59\n", "");
    fs::write(f.0.join("guide.md"), revised).unwrap();
    let diff = required_failure(&f, CHECK, PAGE);
    assert_eq!(diff.matches("@@ -").count(), 3, "{diff}");
    assert!(diff.contains(" Paragraph 34\n+Extra\n Paragraph 35\n"));
    assert!(diff.contains(" Paragraph 58\n-Paragraph 59\n Paragraph 60\n"));
    assert!(!diff.contains("Paragraph 45"));
}

#[test]
fn sync_help_states_the_required_include_dependency() {
    let f = Fixture::new();
    let out = f.run(&["sync", "--help"]);
    let help = String::from_utf8(out.stdout).unwrap();
    assert!(help.contains("Requires --check."), "{help}");
}

#[test]
fn list_shows_only_active_specs_and_keeps_stale_pages_read_only() {
    let f = region_fixture();
    let run = |extra: &[&str], code| {
        let out = f.run(&[&["sync", "--list", PAGE][..], extra].concat());
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    assert_eq!(run(&[], 0), format!("{PAGE}:3: pending {REQUIRED}\n"));
    assert_eq!(f.read(PAGE), REQUEST.as_bytes());
    let original = refresh(&f);
    assert_eq!(
        run(&["--check", "--require-include", REQUIRED], 0),
        format!("{PAGE}:3: fresh {REQUIRED}\n")
    );
    fs::write(f.0.join("guide.md"), REGION.replace("Overview", "Changed")).unwrap();
    let stale = format!("{PAGE}:3: stale {REQUIRED}\n");
    assert_eq!(run(&[], 0), stale);
    assert_eq!(run(&["--check"], 1), stale);
    assert_eq!(f.read(PAGE), original.as_bytes());
    let damaged = original.replace("Overview", "Edited");
    fs::write(f.0.join(PAGE), &damaged).unwrap();
    assert_eq!(run(&[], 1), format!("{PAGE}:3: error {REQUIRED}\n"));
    assert_eq!(f.read(PAGE), damaged.as_bytes());
    fs::write(f.0.join(PAGE), format!("~~~\n{REQUEST}~~~\n")).unwrap();
    assert_eq!(run(&[], 0), "");
    assert_eq!(run(&["--require-include", REQUIRED], 2), "");
}

#[test]
fn related_pages_share_only_independent_regions_in_read_only_modes() {
    let f = region_fixture();
    fs::write(f.0.join("demo.md"), "## Title\nBody").unwrap();
    fs::write(
        f.0.join("guide.md"),
        format!("{REGION}<!-- mdrun:include demo.md#title source -->\n"),
    )
    .unwrap();
    let page = refresh(&f);
    let list = f.run(&["sync", "--list", "guide.md", PAGE]);
    assert!(list.status.success(), "{list:?}");
    assert_eq!(
        String::from_utf8(list.stdout).unwrap(),
        format!("guide.md:8: pending demo.md#title source\n{PAGE}:3: fresh {REQUIRED}\n")
    );
    let guide = f.read("guide.md");
    assert_eq!(f.run(&["sync", PAGE, "guide.md"]).status.code(), Some(1));
    assert_eq!(f.read("guide.md"), guide);
    let check = f.run(&["sync", "--check", PAGE, "guide.md"]);
    assert_eq!(check.status.code(), Some(1));
    assert!(
        check.stderr.is_empty() && String::from_utf8_lossy(&check.stdout).contains("+Body"),
        "{check:?}"
    );
    assert_eq!(f.read("guide.md"), guide);
    assert!(f.run(&["sync", "guide.md"]).status.success());
    assert!(
        f.run(&["sync", "--check", "guide.md", PAGE])
            .status
            .success()
    );
    assert_eq!(f.read(PAGE), page.as_bytes());
    fs::write(f.0.join("guide.md"), REGION).unwrap();
    for spec in ["../guide.md", "../guide.md#overview"] {
        fs::write(f.0.join(PAGE), REQUEST.replace(REQUIRED, spec)).unwrap();
        assert_eq!(
            f.run(&["sync", "--list", "guide.md", PAGE]).status.code(),
            Some(1)
        );
    }
    fs::write(
        f.0.join("guide.md"),
        format!("{REGION}<!-- mdrun:include guide.md region=intro -->"),
    )
    .unwrap();
    assert_eq!(
        f.run(&["sync", "--list", "guide.md"]).status.code(),
        Some(1)
    );
}

#[test]
fn check_reports_every_independent_error_and_keeps_valid_diffs() {
    let f = region_fixture();
    let text = "<!-- mdrun:include ../guide.md#overview source -->\n<!-- mdrun:include missing.md -->\n<!-- mdrun:include absent.md -->\n";
    fs::write(f.0.join(PAGE), text).unwrap();
    fs::write(f.0.join("docs/second.md"), "No copy").unwrap();
    let message = required_failure(
        &f,
        &[
            CHECK,
            &[
                "--require-include",
                "../guide.md source",
                "docs/second.md",
                "unknown.md",
            ],
        ]
        .concat(),
        PAGE,
    );
    for expected in [
        "unknown.md",
        "docs/page.md:2:",
        "missing.md",
        "docs/page.md:3:",
        "absent.md",
        "docs/second.md",
        "found 0",
        "../guide.md source",
        "line 1",
        "../guide.md#overview source",
        "+## Overview",
    ] {
        assert!(message.contains(expected), "{expected}: {message}");
    }
    assert_eq!(
        message.matches("expected exactly one include").count(),
        4,
        "{message}"
    );
    fs::write(f.0.join(PAGE), REQUEST.repeat(2)).unwrap();
    let duplicate = required_failure(&f, CHECK, PAGE);
    assert!(
        duplicate.contains("found 2")
            && duplicate.contains("line 3")
            && duplicate.contains("line 8"),
        "{duplicate}"
    );
    assert!(
        !duplicate.contains("error: docs/page.md: required:"),
        "{duplicate}"
    );
}

#[test]
fn damaged_excerpts_cannot_activate_embedded_sources_or_block_other_pages() {
    let f = region_fixture();
    let original = refresh(&f);
    fs::write(f.0.join("docs/hidden.md"), "PRIVATE BODY").unwrap();
    fs::write(f.0.join("docs/other.md"), REQUEST).unwrap();
    let damaged = original.replace("## Overview", "<!-- mdrun:include hidden.md -->");
    fs::write(f.0.join(PAGE), &damaged).unwrap();
    let report = required_failure(&f, &[CHECK, &["docs/other.md"]].concat(), PAGE);
    assert!(
        report.contains("expected closing")
            && report.contains("docs/other.md:3:")
            && !report.contains("PRIVATE BODY"),
        "{report}"
    );
    let write = f.run(&["sync", "docs/other.md", PAGE]);
    assert_eq!(write.status.code(), Some(1));
    assert_eq!(f.read("docs/other.md"), REQUEST.as_bytes());
    assert_eq!(f.read(PAGE), damaged.as_bytes());
}

#[test]
fn sync_help_explains_who_creates_the_closing_marker() {
    let help = String::from_utf8(Fixture::new().run(&["sync", "--help"]).stdout).unwrap();
    assert!(
        help.contains("<!-- /mdrun:include -->") && help.contains("automatically"),
        "{help}"
    );
}
