# Living documentation

Keep the [gallery](../examples/README.md) runnable and let a reviewer see the same evidence in the [README](../../README.md). Two failures need different remedies. A command can stop producing the recorded result, or a page can fall behind a reviewed recording. Never refresh either automatically in CI.

## Sequence and acceptance

1. [x] Replay the named local examples in source CI. Check the greeting, log, filename, both SQL notebooks and HTTP responses against independent expectations. Reuse the payment change test and existing warm demo. Never execute the README as a document.
2. [x] Run separate weekly and manual checks against the latest stable sqlite-utils and Rodney releases. Report the exact releases, exercise the README badge export and browser interaction, check image references and leave visual review to people. Keep original tool versions as recording provenance. A removed option or changed result must surface for review without blocking unrelated pull requests.
3. [x] Specify local inclusion and test the design against real excerpts. A single opening comment must suffice. Require a way to distinguish a new insertion from damage to an existing one and protect handwritten content.
4. [x] Implement `mdrun sync FILE... [--check]` with tests for insertion, refresh, no changes, stale copies, invalid inputs, preservation and never executing commands. Update the CLI, manuals and product contract. Keep the existing Showboat commands and session protocol unchanged.
5. [x] Replace selected duplicated README excerpts with inclusions. Keep independent checks of the displayed answers. Check freshness in source CI and demonstrate that a changed source fails until a deliberate refresh.
6. [x] Teach maintaining a page as a third use case. Show author input, actual generated Markdown, a change and the review workflow. Link the guide, gallery and CI instructions. Check navigation and review the result as a new reader.

## Inclusion contract

Write `<!-- mdrun:include path.md -->` on a line of its own. An optional `#section-id` on the path selects a heading and its descendants. Alternatively, [name a region](../guides/sync.md#require-a-named-region) to set both boundaries independently of headings. An optional `source` after the selector shows literal Markdown, as the badge example needs. Retain the heading. Keep relative links and heading levels verbatim, so authors can choose excerpts that make sense on the destination page. There is no implicit heading or URL rewriting.

On insertion add `checksum=…` inside the opening marker and finish with `<!-- /mdrun:include -->`. A generated opener must have a matching end and intact content. This distinguishes a lost end marker from a new request and catches local edits before replacement. Reject ambiguous sections, orphan markers and nested regions. Give the page and line in diagnostics.

Resolve a local source relative to its page. Include ordinary Markdown or show it literally inside a safe fence. Allow a named section and omit generated recording metadata from published excerpts. Preserve surrounding bytes and avoid interpreting example comments inside fences. Only named regions may share a source with unrelated includes. Reject overlaps without expanding or checking those other excerpts.

Validate all requested pages before writing. A check must show changed lines with context confined to each stale excerpt, without changing files. Each `--require-include` must match one active directive on every page, even when other directives are current. Report independent failures and show the selectors found. [Listing and checking related pages](../guides/sync.md#inspect-related-pages) permit independent named regions across pages in the same command. Writes still require separate inputs and destinations. No command execution, remote fetching, nested includes or templates.

## Remaining qualification

The [README](../../README.md#keep-a-readme-up-to-date) includes the badge walkthrough and two notebook sections. The recording tutorial retains its separate header excerpt to illustrate the actual date and ID. The [sync guide](../guides/sync.md) and its [integration test](../../tests/integration/document_cli/sync.rs) demonstrate a stale explanation even when replay still passes.

- [x] Restore the [dependency gate](../security.md#dependency-quarantine) with [reviewed fixes](../dependencies.md#adoption-evidence) for the yanked crates and serde_json advisories. The complete lockfile passed locally on 2026-12-13.
- [x] [Source qualification](https://github.com/mbackschat/mdrun/actions/runs/49129907867) and [both latest-tool jobs](https://github.com/mbackschat/mdrun/actions/runs/49130789838) passed on 2026-12-13 at `6d6407143beec8ae0c9a2d837f28f47610fafc38`. The latter exercised the badge export with sqlite-utils 4.3 and the browser interaction with Rodney 0.4.0. Screenshot appearance still requires visual review.
