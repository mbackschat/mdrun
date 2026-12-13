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
