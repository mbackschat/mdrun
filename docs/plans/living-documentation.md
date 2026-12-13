# Living documentation

Keep the [gallery](../examples/README.md) runnable and let a reviewer see the same evidence in the [README](../../README.md). Two failures need different remedies. A command can stop producing the recorded result, or a page can fall behind a reviewed recording. Never refresh either automatically in CI.

## Sequence and acceptance

1. [x] Replay the named local examples in source CI. Check the greeting, log, filename, both SQL notebooks and HTTP responses against independent expectations. Reuse the payment change test and existing warm demo. Never execute the README as a document.
2. [x] Run separate weekly and manual checks against the latest stable LOCmetry and Rodney releases. Report the exact releases, exercise the README shop and browser interaction, check image references and leave visual review to people. Keep original tool versions as recording provenance. A removed option or changed result must surface for review without blocking unrelated pull requests.
3. [ ] Specify local inclusion and test the design against real excerpts. A single opening comment must suffice. Require a way to distinguish a new insertion from damage to an existing one and protect handwritten content.
4. [ ] Implement `mdrun sync FILE... [--check]` with tests for insertion, refresh, no changes, stale copies, invalid inputs, preservation and never executing commands. Update the CLI, manuals and product contract. Keep the existing Showboat commands and session protocol unchanged.
5. [ ] Replace selected duplicated README excerpts with inclusions. Keep independent checks of the displayed answers. Check freshness in source CI and demonstrate that a changed source fails until a deliberate refresh.
6. [ ] Teach maintaining a page as a third use case. Show author input, actual generated Markdown, a change and the review workflow. Link the guide, gallery and CI instructions. Check navigation and review the result as a new reader.

## Design under test

Resolve a local source relative to its page. Include ordinary Markdown or show it literally inside a safe fence. Allow a named section and omit generated recording metadata from published excerpts. Preserve surrounding bytes and avoid interpreting example comments inside fences. Validate all requested pages before writing. A check must show differences without changing files. No command execution, remote fetching, nested includes or templates.

Reassess each step against the real examples. Keep publishing distinct from execution, correctness review and release qualification. Record local checks separately from hosted results.
