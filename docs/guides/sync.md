# Keep a page in sync with a recording

You verified a walkthrough, corrected its explanation and sent it for review. A reader points out that your README still shows the old explanation. Replaying the walkthrough again will pass. The stale text lives on another page.

Use `mdrun sync` to copy the reviewed Markdown into a local page and `mdrun sync --check` to find stale copies. Share the updated page as usual. Readers can see the example without installing mdrun.

The published 0.1.0 binary lacks `sync`. Use a [development build](../../README.md#install-and-get-help) and put its `target/release` directory first on your `PATH`. Check with `mdrun sync --help` before starting.

## Publish a first example

In an empty directory, save the [filename recording](../examples/basename.md?raw=true) as `basename.md`. It uses the standard `basename` command to turn a path into a report label. No CSV file is needed. You can also [write or record the example yourself](documents.md#first-recording).

Create `page.md` with this single line. Leave a blank line on either side if you add surrounding text.

```markdown
<!-- mdrun:include basename.md -->
```

Read the recording. Run these commands from the directory with both files.

```sh
mdrun verify basename.md
mdrun sync page.md
mdrun sync page.md --check
```

All three commands succeed quietly. Open `page.md` as text. It now contains this Markdown.

````markdown
<!-- mdrun:include basename.md checksum=8503ee5b3c6b6020 -->

# Extract a filename from a path

Remove the directory and file extension.

```sh
basename /reports/sales.csv .csv
```

```output
sales
```

<!-- /mdrun:include -->
````

The title, explanation, command and result appear on the rendered page. The comments are invisible. The closing comment tells mdrun where your own writing resumes. The checksum lets mdrun detect edits inside that region. Only the original recording keeps its generated date and document ID.

## Catch an outdated explanation

In `basename.md`, change “Remove the directory and file extension.” to “Keep just the report name.” Leave `page.md` untouched.

```sh
mdrun verify basename.md
mdrun sync page.md --check
```

The command still prints `sales`, so verification passes. The second command leaves the page alone and exits 1. Look for these lines in the diff.

```diff
-Remove the directory and file extension.
+Keep just the report name.
```

After reviewing the change, run `mdrun sync page.md` again. The updated paragraph now reads as follows.

```markdown
Keep just the report name.
```

Run `mdrun sync page.md --check` to confirm that the page is current. For a change to the command or its output, [review a candidate recording](documents.md#check-changes-without-overwriting-evidence) before refreshing the page.

## Choose what readers see

| Put this line in a page at the project root | Result |
| --- | --- |
| `<!-- mdrun:include docs/examples/locmetry.md -->` | Render the walkthrough as ordinary Markdown |
| `<!-- mdrun:include docs/examples/locmetry.md source -->` | Display its Markdown in a code fence, as in the [CLI example](../../README.md#demonstrate-a-cli-feature) |
| `<!-- mdrun:include docs/examples/reminders.md#how-much-is-outstanding source -->` | Display just the [first notebook section](../../README.md#keep-a-living-notebook), including its heading |

A section includes its subheadings and ends just before the next heading at the same or higher level. Use headings written with one to six `#` signs. For the identifier, lowercase ASCII letters, replace spaces with hyphens and discard characters other than ASCII letters, digits and hyphens. The identifier must be unique. For example, “How much is outstanding?” becomes `how-much-is-outstanding`.

Sources can be ordinary Markdown. Heading levels, link destinations and image paths stay as written. Check that they work from the destination. Use `source` to show literal Markdown. mdrun chooses a fence longer than the backticks inside it. The command ignores instructions inside backtick and tilde fences.

## Update safely

- **Review paths first.** Even `--check` can display local file contents. A relative path can leave the project through `..` or a symlink. Use trusted pages and inspect the diff before sharing it.
- **Keep inputs simple.** Use UTF-8 files, local paths without spaces and unindented comments on their own lines. Paths start at the page, regardless of `--workdir`. A source cannot itself contain active includes. There is no remote fetch, command execution or upload.
- **Protect your writing.** Edit the source or write outside the comments. If a generated region was edited or a marker is missing, save any changes you want to keep. Restore the last intact region or replace the entire damaged region with one fresh opening comment. Run sync again. The checksum detects accidental edits only.
- **Check several pages together.** For example, `mdrun sync page.md notes.md --check` checks two existing pages. Use distinct regular files without symlinks or hard links. All pages are validated before updates. Each file is replaced separately, so a write error can leave earlier pages updated.

## Adopt this in CI

Start with one copied example. Keep the verified recording and its inputs. Replace the old copy with an include line, run sync and review the new page. Save the page with both generated comments. A Showboat recording can remain [in its original format](showboat-migration.md).

From the mdrun project root, check the excerpts on the README without installing LOCmetry, SQLite or jq.

```sh
mdrun sync README.md --check
```

Use a separate [replay check](verification.md#how-this-project-checks-the-gallery) with the tools and inputs required by each recording. Review changes to the evidence before updating a published page. Avoid running `verify` on a whole tutorial that mixes setup, alternatives and examples.
