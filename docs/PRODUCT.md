# Product contract

mdrun turns Markdown examples into repeatable checks and lets cooperative applications reuse startup across calls. This document defines the behavior users and integrations can rely on. For a working first example, use the [README](../README.md); for component design, use the [architecture guide](architecture.md).

The public version-1 session and SDK contract is frozen. The [implementation plan](PLAN.md) identifies qualified revisions, and [distribution](distribution.md) records installation checks and platform limits. Qualification of mdrun does not establish safe reuse or cold/warm parity for an arbitrary application.

## Implemented behavior

This page describes the source tree. Use a current source build for [unreleased features](../CHANGELOG.md#unreleased).

Ordinary execution starts a process for each command. A managed session can instead forward eligible calls to an application worker that remains alive. The host is a standalone Rust executable; invoked commands and workers still need their own interpreters and runtimes.

| Task | Commands and behavior |
| --- | --- |
| Author a demonstration | `init`, `note`, `exec`, `image` and `pop` create and edit Markdown, capture combined stdout/stderr, include copied images and undo the last entry. Text, code and image inputs can come from stdin. |
| Check or update results | `verify` replays commands and compares captures. Ordinary verification leaves the input document unchanged; `--output` writes updated captures, including in place when the input path is explicitly selected. |
| Publish reviewed excerpts | `sync FILE...` updates local inclusions. `--check` reports stale pages without writing. Both work without executing commands. |
| Recreate authoring steps | `extract` emits shell commands that reconstruct a document. |
| Inspect commands | `list` inventories executable blocks; `preview` returns original fenced source without execution. Their precise contracts are below. |
| Reuse application startup | Native sessions and the Node, JVM and Python SDKs implement the [version-1 execution contract](plans/session-protocol.md). Application adapters establish eligibility and cleanup. |
| Read help offline | `guide TOPIC` prints a full guide. Use `--sections` to list section identifiers or `--section ID` to retrieve one section. Links to repository pages target the binary's release tag. |
| Deliver recordings remotely | Configured remote delivery uses form/multipart requests. The [reference](guides/reference.md) owns delivery and failure behavior. |

New documents identify mdrun. Editing preserves untouched legacy source and metadata. Working-directory selection, command exit statuses, image alt text and extraction quoting are part of the document contract, detailed below and in the [document guide](guides/documents.md).

Clap owns parsing, help and version output. Informational requests exit 0; invalid or missing arguments exit 2; document/verification failures exit 1. `exec` returns the child status, with 255 for signal termination on qualified Unix behavior. No installed Showboat or language runtime is required to start the host; its compiled Rust dependencies supply the host functionality.

## Publishing excerpts

The command `sync` recognizes standalone, unindented `<!-- mdrun:include path.md -->` lines outside backtick and tilde fences. Resolve each UTF-8 source relative to the page. A unique `#section-id` selects a heading and its descendants. Alternatively, `region=NAME` selects the text between a unique pair of matching `mdrun:region NAME` and `/mdrun:region NAME` comments. The optional word `source` displays literal Markdown. Preserve headings, link destinations and code. Omit the standard paired date and document ID under a recording title. No template expansion, recursive inclusion, command execution or remote delivery occurs.

The first update adds a checksum to the opening comment and a closing `<!-- /mdrun:include -->`. Later updates check the enclosed text before replacing it. Detect accidental edits across LF and CRLF checkouts. Preserve surrounding text. Reject malformed or unmatched markers, ambiguous sections and self-inclusion. A write cannot use another destination as a source. Validate all pages before publication. Replace each changed file independently. An I/O failure can leave earlier files updated.

A named region may share a source with unrelated includes. Reject an active include inside the selected region or a region overlapping a generated block. Whole-file and heading selections reject active includes anywhere in the source.

Read-only commands can select an independent named region from another listed page. `--list` prints each active include’s location, state and selector. Valid stale or pending copies only fail with `--check`. Checking alone prints unified diff hunks confined to each stale excerpt and succeeds silently for current pages. Both modes report independent errors together on stderr and exit 1 on error.

Each optional `--require-include SPEC` requires `--check` and exactly one active match per checked page by resolved path, selector and literal mode. Missing or duplicate requirements show the expected and actual selectors. Without requirements a page with no includes passes. Review include paths and content before publishing. Relative references retain their spelling and resolve from the published page.

## Required document behavior

Retain Showboat’s seven document commands, familiar options, document format and execution behavior against a pinned release. On 2026-11-16 the owner explicitly replaced exact CLI mimicry with normal library-based parsing: use clap for argument handling, help, version and diagnostics; do not reproduce incidental parser quirks or write a custom option parser. The [compatibility plan](plans/compatibility.md) owns the inventory and baseline qualification. Preserve unmanaged Markdown and legacy provenance; newly authored documents identify mdrun truthfully. Do not rewrite a corpus merely to change branding.

Required commands are `init`, `note`, `exec`, `image`, `pop`, `verify` and `extract`. Required behavior includes stdin inputs, command failures, interpreter selection, working directories, captured output, image copying/alt text, exact output comparison with interpreter status in mismatch headers, updated-copy output, extraction/quoting, timestamps/IDs, help/version/options and remote streaming. Recording and verification must operate without an installed Showboat executable; upstream is a test oracle only.

## Discovery behavior

`list FILE... [--filter TEXT] [--json]` lists replay-recognized executable blocks in file/block order, including existing unnamed Showboat commands and commands without recorded output. It excludes image and output blocks. Entries identify the file, zero-based parsed-block index, one-based opening-fence line, nearest preceding title/ATX heading, interpreter and first command line. The filter is a case-sensitive literal substring across filename, heading and complete command text. Positions locate blocks in the current document and are not persistent IDs. Setext headings are not interpreted.

JSON is an array of objects with `file`, `block`, `line`, `heading`, `interpreter` and `summary`; heading is null when absent. Inventory requires UTF-8 paths, headings, interpreters and command text and reports invalid text without emitting a partial inventory. Plain output escapes control characters so each entry occupies one row. `preview FILE BLOCK` emits the complete original fenced source span, preserving arbitrary bytes and line endings, and rejects missing or non-executable blocks. It uses replay's parser and performs no shell evaluation, variable expansion, stdin consumption or worker startup.

With a filter, `--match-excerpt` adds a [bounded excerpt](guides/documents.md#find-inspect-and-recreate) and one-based source line for a command match or a preview for a metadata match. Only this option adds the `match_excerpt` JSON field.

Selection initially operates on whole documents. Names, tag metadata, interactive pickers and partial block execution are [deferred](DEFERRED.md); discovery does not require rewriting the existing corpus or introducing dependencies between blocks.

## Required execution behavior

The host is generic Rust; JVM, Node and Python SDKs implement the external versioned protocol, and application adapters qualify callable entry points and reset/resource behavior. Each session has one accelerated binding. Independent application fixtures exercise the shared boundary; application-specific build, eligibility and reset policies remain outside the host.

Fast execution is the ordinary development route for qualified cooperative bindings; unqualified commands execute normally. Explicit cold execution exercises the actual packaged launcher with original context and descriptors and starts no warm machinery. Session-local native forwarding preserves existing shell blocks, pipes, redirects and executable names. Runtime/application initialization may be reused; command results may not be cached implicitly.

| Boundary | Required guarantee |
| --- | --- |
| Binding | Prepared worker argv, absolute cold launcher and immutable artifact identity supplied externally; fixed startup context captured by the host or explicitly configured |
| Admission | Side-effect-free classification before acceptance; no stdin consumption during classification; no retry after acceptance |
| Context | Unsupported cwd/PWD, environment, umask, terminal, encoding or startup-option differences select cold before execution; bindings may explicitly declare qualified `SHLVL`/`_` irrelevance for warm comparison only |
| Streams | Lazy input, streamed binary output, bounded backpressure and descriptor fidelity; frame bounds are not total-input bounds |
| Sequential reuse | Invocation ownership extends through output flush and client acknowledgement, including cold calls |
| Failures | Application status is distinct from infrastructure/cleanup status; masked transport failures still fail the session |
| Ownership | Cancellation, owner loss, worker failure and descendant exit within assigned process groups are observed; uncertain cleanup invalidates reuse and success |
| Resource exclusion | Generic external resource identities remain excluded through observed cleanup of assigned groups, including parent loss |
| Sessions | At most one sequential worker per document; explicit cold starts none; an outer authoring session may span multiple CLI processes |
| Scheduling | Bounded parallel independent documents; document failure stops admission and drains healthy launched peers; cancellation or custody-wide failure stops all scopes |
| Reporting | Versioned machine-readable application/infrastructure results, route counts/reasons, worker starts, identities and preparation/replay timing; no credentials or report data in captured command output |

For diagnostics, `session`, bound `verify` and `verify-many` accept `--trace FILE`. The [invocation trace](guides/sessions.md#reading-an-invocation-trace) records startup and call progress in a new private file. The version-1 report and process exit status remain authoritative.

## Platforms and distribution

Target macOS and Linux first. A small standalone native host is required; target runtimes remain external. More than one host process may implement supervision/forwarding. Qualify exact OS/architecture versions and a representative binary-size budget before release. Windows qualification is [deferred](DEFERRED.md).

Managed scripts and applications must keep descendants in their assigned process group and stop/await background jobs for successful orderly completion. Shell monitor mode (`set -m`), independently created process groups and daemonization are unsupported by the portable backend. These can be ordinary application features; the limitation does not depend on hostile intent. The host cleans and observes assigned groups, cannot reliably detect every group departure, and does not contain arbitrary descendant trees. Outside this cooperation boundary, a descendant may survive a successful report and released exclusion. The owner accepted this boundary on 2026-11-16. Host/OS failure remains outside the guarantee. No global daemon, bundled language runtimes, package manager or plugin marketplace is required.
