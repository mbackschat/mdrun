# Living documentation

Keep the [gallery](../examples/README.md) runnable and let a reviewer see the same evidence in the [README](../../README.md). Two failures need different remedies. A command can stop producing the recorded result, or a page can fall behind a reviewed recording. Never refresh either automatically in CI.

## Sequence and acceptance

1. [x] Replay the named local examples in source CI. Check the greeting, log, filename, both SQL notebooks and HTTP responses against independent expectations. Reuse the payment change test and existing warm demo. Never execute the README as a document.
2. [x] Run separate weekly and manual checks against the latest stable LOCmetry and Rodney releases. Report the exact releases, exercise the README shop and browser interaction, check image references and leave visual review to people. Keep original tool versions as recording provenance. A removed option or changed result must surface for review without blocking unrelated pull requests.
3. [x] Specify local inclusion and test the design against real excerpts. A single opening comment must suffice. Require a way to distinguish a new insertion from damage to an existing one and protect handwritten content.
4. [x] Implement `mdrun sync FILE... [--check]` with tests for insertion, refresh, no changes, stale copies, invalid inputs, preservation and never executing commands. Update the CLI, manuals and product contract. Keep the existing Showboat commands and session protocol unchanged.
5. [x] Replace selected duplicated README excerpts with inclusions. Keep independent checks of the displayed answers. Check freshness in source CI and demonstrate that a changed source fails until a deliberate refresh.
6. [x] Teach maintaining a page as a third use case. Show author input, actual generated Markdown, a change and the review workflow. Link the guide, gallery and CI instructions. Check navigation and review the result as a new reader.

## Inclusion contract

Write `<!-- mdrun:include path.md -->` on a line of its own. An optional `#section-id` on the path selects a heading and its descendants. An optional `source` after the path shows literal Markdown, as the LOCmetry example needs. Retain the heading. Keep relative links and heading levels verbatim, so authors can choose excerpts that make sense on the destination page. There is no implicit heading or URL rewriting.

On insertion add `checksum=…` inside the opening marker and finish with `<!-- /mdrun:include -->`. A generated opener must have a matching end and intact content. This distinguishes a lost end marker from a new request and catches local edits before replacement. Reject ambiguous sections, orphan markers and nested regions. Give the page and line in diagnostics.

Resolve a local source relative to its page. Include ordinary Markdown or show it literally inside a safe fence. Allow a named section and omit generated recording metadata from published excerpts. Preserve surrounding bytes and avoid interpreting example comments inside fences. Validate all requested pages before writing. A check must show differences without changing files. No command execution, remote fetching, nested includes or templates.

## Remaining qualification

The [README](../../README.md#keep-a-readme-up-to-date) includes the LOCmetry walkthrough and two notebook sections. The recording tutorial retains its separate header excerpt to illustrate the actual date and ID. The [sync guide](../guides/sync.md) and its [integration test](../../tests/integration/document_cli/sync.rs) demonstrate a stale explanation even when replay still passes.

- [ ] Restore the existing [dependency gate](../security.md#dependency-quarantine) in a separate dependency review. On 2026-12-13 the locked `pin-project-lite 0.2.17`, `serde 1.0.229`, `serde_core 1.0.229` and `serde_derive 1.0.229` were reported yanked. The newer `pin-project-lite 0.2.19` and `serde 1.0.230` were still inside the waiting period. The documentation feature changes no dependencies.
- [ ] Confirm [source qualification](../../.github/workflows/qualification.yml) and both [latest tool jobs](../../.github/workflows/recordings.yml) on hosted runners once the dependency gate passes. Local checks do not qualify the hosted browser or Linux downloads.
