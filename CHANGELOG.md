# Changelog

## Unreleased

## 0.4.2 — 2026-12-17

- [Showcase CLI options](docs/guides/documents.md#showcase-cli-options) with an offline recording and its resulting Markdown. Find [examples by task](docs/guides/documents.md#examples-by-task) from `mdrun --help`.
- Discover [warm execution](docs/guides/sessions.md#warm-execution) in `mdrun --help`. Run `mdrun guide sessions --section warm-execution` for Python, JVM and Node.js SDK links, recording and replay commands, and how to confirm worker reuse.
- Stop admitting queued launches after the session deadline or observed owner loss. Preserve uncertain cleanup through shutdown and avoid redundant scope stops.
- Reduce idle polling and handoff delays during [batch verification](docs/plans/scheduling.md#scope-transitions).
- Update the JVM SDK to [Jackson Core 2.23.1](docs/dependencies.md#jvm-sdk-development-dependency) for [GHSA-qfgh-52x5-cx93](https://github.com/FasterXML/jackson-core/security/advisories/GHSA-qfgh-52x5-cx93).

## 0.4.1 — 2026-12-13

- Fix a [JVM worker race](sdk/jvm/README.md#shutdown-and-limits) that could drop a protocol fault when the host replied immediately after a complete frame.

## 0.4.0 — 2026-12-13

- [List active includes](docs/guides/sync.md#inspect-related-pages) with `sync --list` and check related pages together. See independent errors in one pass, including the selectors found when an include is missing or duplicated.
- Fix a JVM worker shutdown race that could close the connection before sending a protocol fault.
- [Share a named region](docs/guides/sync.md#require-a-named-region) from a page that includes other walkthroughs. The region must stay clear of their directives and generated copies.
- Review compact diffs from `sync --check`. The help now states that `--require-include` requires `--check`.

## 0.3.0 — 2026-12-13

- Identify session expiry as `session_deadline` in the existing report field and interrupted call trace. [Trace details](docs/guides/sessions.md#reading-an-invocation-trace) distinguish host and client observations.
- [Share named Markdown regions](docs/guides/sync.md#require-a-named-region) and catch missing or duplicate excerpts with `sync --check --require-include`. Read the guide offline with `mdrun guide sync`.
- See the interpreter exit code or termination signal beside each mismatched block in `verify` diffs. Matching output still passes regardless of status.

## 0.2.0 — 2026-12-13

- Watch [three terminal demos](docs/demos/README.md) and try the [badge export](docs/examples/badges.md), a payment update and [eight sqlite-utils calls in one Python worker](examples/warm-sqlite-utils/README.md).
- Clarify [JVM compatibility](sdk/jvm/README.md#prepare-the-sdk) and add Java 25 runtime checks alongside Java 21. Building the SDK from source still requires JDK 21.
- Update `serde_json` to 1.0.157 for [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html) and [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html). Replace the yanked Serde and pin-project-lite versions.
- Publish local Markdown excerpts with `mdrun sync`. Use `--check` to catch stale copies without writing files or executing examples.
- Try a recording and a deliberate mismatch with `mdrun --help`. Shorter command summaries point to focused offline guidance, and `verify` groups options that require `--binding`.
- Fix warm calls on macOS that exited with status 125 when reading from or writing to `/dev/null`. Direct redirection now works for stdin, stdout and stderr.
- Identify failed native streams in the session report when the client can deliver the diagnostic.
- Trace worker startup and individual calls with `--trace FILE` on `session`, bound `verify` and `verify-many`. The version-1 report format is unchanged.
- List or read offline guide sections with `--sections` and `--section ID`. Repository links in guide output target the binary's release tag.
- Show the matching source line in filtered inventories with `list --filter TEXT --match-excerpt`.
- Add runnable JVM examples for development-only Gradle integration and safe handling of parser diagnostics.

## 0.1.0 — 2026-11-16

Initial release.

- Record, edit and verify executable Markdown, including images, extraction and remote streaming.
- Discover command blocks with read-only filtering, JSON inventory and preview.
- Reuse cooperative JVM, Node and Python workers with managed sessions, bounded document scheduling, resource custody and versioned reports.
- Native macOS Apple Silicon and Linux x86_64/arm64 packages, offline guides and manuals, versioned SDK archives and a Python SDK wheel.
