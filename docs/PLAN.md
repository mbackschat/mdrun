# Implementation plan

GitHub and Homebrew now publish [mdrun 0.4.0](https://github.com/mbackschat/mdrun/releases/tag/v0.4.0). [Distribution](distribution.md#published-040-checkpoint) records the exact revision, workflow results, installation checks and platform limits. The public version-1 contract remains frozen. The [historical timeout, remaining polling and structural debt](#open-simplification-findings) remain open.

The [first release checkpoint](distribution.md#published-010-checkpoint) retains the original publication and installation evidence.

## 0.4.1 changes

- [JVM fault delivery](../sdk/jvm/README.md#shutdown-and-limits) now checks whether a frame is partially written. [Post-release macOS CI on Java 25](https://github.com/mbackschat/mdrun/actions/runs/49167656472/attempts/1) saw EOF after a malformed argument. The [regression fixture](../tests/runtime/jvm/FaultBoundary.java) holds the sender lock after a complete frame and reproduces the lost fault independently of channel closure. The hosted log does not establish the thread schedule.

## 0.4.0 changes

- [Read-only inventory](guides/sync.md#inspect-related-pages) shows include locations, selectors and freshness. Related pages can be checked together and validation reports independent failures in one pass.
- [Release qualification](distribution.md#how-maintainers-qualify-these-artifacts) uses the source runner for differential checks, isolates timing-sensitive fixtures and automates Homebrew checks. The [hosted checks passed on all three platforms](distribution.md#published-040-checkpoint). The causes of the [earlier failures](distribution.md#published-030-checkpoint) remain unconfirmed.
- [JVM shutdown](../sdk/jvm/README.md#shutdown-and-limits) gives the first stopping thread ownership of fault delivery and channel closure. The diagnosis reproduces a possible cause of the earlier EOF without establishing the original thread schedule.
- [Publishing](guides/sync.md#require-a-named-region) allows independent named regions in files with other includes. Read-only checks show compact differences within each stale excerpt. The [inclusion contract](plans/living-documentation.md#inclusion-contract) retains the restrictions on nested includes.

## 0.3.0 changes

- [Session diagnostics](guides/sessions.md#reading-an-invocation-trace) distinguish session expiry from a disconnected client using the existing version-1 failure string. Private native fault reporting and optional trace details leave the SDK protocol and report schema intact.
- [Publishing](guides/sync.md#require-a-named-region) supports named regions, per-page include requirements and offline help. Source CI requires the three published README excerpts.
- [Verification](plans/compatibility.md#intentional-differences) shows interpreter status with mismatches while retaining output-only comparison.

## 0.2.0 changes

- The [three terminal demos](demos/README.md) cover the sqlite-utils badge export, the payment notebook and [Python worker reuse](../examples/warm-sqlite-utils/README.md). Preserve executable examples and fixed playback timelines alongside the GIFs. [Hosted checks](plans/living-documentation.md) cover the underlying examples.
- [JVM runtime checks](distribution.md#how-maintainers-qualify-these-artifacts) passed on Java 21 and 25 with one JDK 21 build per platform.
- General documentation points to the [latest release](https://github.com/mbackschat/mdrun/releases/latest). SDK archive, wheel and document-header tests use the package version. [Pinned consumer examples](sdk-distribution.md) and original recording metadata retain their versions.
- [Reviewed dependency fixes](dependencies.md#adoption-evidence) replace four yanked versions and update serde_json for two advisories. The [14-day quarantine](security.md#dependency-quarantine) applies to feature releases. Verified fixes can be adopted immediately.
- [Living documentation](plans/living-documentation.md) adds [local Markdown inclusion](guides/sync.md) to the README and separate [checks for recorded results and stale copies](guides/verification.md#how-this-project-checks-the-gallery).
- [CLI help](plans/usability.md) uses a [filename example](examples/basename.md) to show a matching replay and a mismatch, points to individual guide sections and groups the verification options that require a binding.
- [Managed execution](guides/sessions.md) handles macOS null-device redirection and reports native descriptor failures when the client can deliver them. The optional [invocation trace](guides/sessions.md#reading-an-invocation-trace) keeps call timings separate from frozen version-1 reports. It does not record batch custody or establish the cause of the [open publication timeout](#open-simplification-findings).
- [Offline guides](guides/README.md) support section selection and release links. [Filtered inventory](guides/documents.md#find-inspect-and-recreate) can include matching source lines.
- The [Gradle example](../examples/gradle-jvm/README.md) and [JVM adapter examples](../sdk/jvm/examples/README.md) exercise development-only packaging, character ownership and application diagnostics with the existing SDK.

## Approved simplification follow-up

- [x] Preserve owner read/write permissions for batch publication files, output spools and reports under owner-bit-masking umasks; preserve the complete accepted cleanup-timeout domain with failing regressions before fixes.
- [x] Measure the post-simplification host before changing coordinator waits, then replace fixed per-frame waits with event-driven wakeups while retaining bounded queues, deadline/control priority and cleanup semantics. Record byte/route/identity-checked [before/after evidence](performance.md#coordinator-wakeup-measurements).
- [x] Guard and fix the confirmed batch finalization hang when publication custody becomes uncertain, preserving retained custody and bounded report delivery. A controlled Linux reproduction establishes this defect in both the earlier candidate and the coordinator follow-up; the preceding hosted blocked-output failure lacks a retained trace and cannot be attributed conclusively. The new guard fails before the correction and passes afterward alongside the unchanged ordinary blocked-output assertions.
- [x] Independently review the wakeup and teardown changes, then complete fresh macOS/Linux runtime, SDK, streaming, terminal and differential qualification for an identified revision. [CI 43896061768](https://github.com/mbackschat/mdrun/actions/runs/43896061768) and [CodeQL 43896061766](https://github.com/mbackschat/mdrun/actions/runs/43896061766) pass at `bbe19d93a4d73ed96cd5d62f901fe05ec285f10b`.
- [x] Complete exact-revision non-publishing native-package and SDK archive/wheel qualification, then audit the assembled candidate assets. All three native builds, SDK consumption and assembly pass in [run 43896063039](https://github.com/mbackschat/mdrun/actions/runs/43896063039) at the same `bbe19d9` revision. The independent audit verifies all fifteen checksums, source/build identities, thirteen manuals per native archive, notices, formula and four SDK consumer routes; [distribution](distribution.md) records the artifacts.

The artifact run was cancelled after every build, runtime, SDK and assembly job and both Linux differentials passed; only its redundant macOS differential was still queued. The exact same revision already passed that differential in source CI. The artifact run is therefore recorded as cancelled, not wholly successful. A future release tag must pass its own complete workflow before publication.

Read-only review did not establish a reachable unbounded standalone pending queue: production launches are constrained and failed launches abort. The internally generated custodian configuration is validated and written into a protected directory; extra type/size checks remain optional defensive consistency, rather than a demonstrated release blocker. Broader standalone/scoped custody unification remains outside this follow-up.

## Open simplification findings

The completed tasks above cover demonstrated fixes and the measured host-coordinator improvement. The following findings remain open; qualification passes are not evidence that their causes or costs have disappeared. The order below is the recommended next work, not a claim that all three are demonstrated product defects.

| Priority | Open finding | Recommended next work and completion evidence |
| --- | --- | --- |
| 1 | Original hosted publication timeout remains unattributed | Preserve custody snapshots, batch wait state and relevant process observations before teardown on abnormal completion, and guard that evidence path with an injected failure. The current guard preserves custody snapshots and stderr on its external timeout; this does not reconstruct the missing original trace. Investigate a captured recurrence against explicit hypotheses. Close the historical attribution only with causal evidence; repeated green runs or the separate `bbe19d9` reproduction cannot prove it. |
| 2 | Broker and custodian still poll | The [broker](../src/session/broker.rs) retains a 5 ms tick, and the [custodian](../src/session/custody.rs) waits on its owner socket for up to a nominal 10 ms before scanning anchor activity. Measure remaining handoff latency and idle wakeups before changing these waits; the interval is not a scheduler-independent latency bound. Qualify any readiness-driven replacement with before/after measurements, missed-wakeup guards, deadline priority, owner loss and retained-custody controls. Host-only measurements do not close this item. |
| 3 | Duplicated scope transitions and large batch orchestration remain maintenance risks | Separate batch admission, publication and finalization into reviewable responsibilities under existing failure/reporting guards. Audit broker/custodian transitions against one explicit transition contract, preserving independent validation at the native authority boundary. Share only genuinely identical rules; do not equate fewer copies with safer ownership. Require behavior-preserving lifecycle/reporting tests and independent review before closing the structural work. |

Release review must explicitly account for the unresolved incident and distinguish it from performance work and maintenance debt.

## Earlier candidate evidence

Earlier non-publishing evidence: [run 43874321121](https://github.com/mbackschat/mdrun/actions/runs/43874321121) passes all eleven qualification/build/SDK/assembly jobs at `f643259f9ddbed1936c1600ccdcfe14dd4f68d3b`. This includes macOS arm64 and Linux x86_64/arm64 runtimes and Showboat differentials, all native archives, actual Debian/Fedora package installation/removal, thirteen manuals, isolated SDK archive preparation and `uv` wheel consumption through the packaged host. The first attempt could not acquire macOS ARM runners and executed no macOS steps; one same-revision infrastructure retry succeeded, preserving successful Linux results. Publication was skipped. [Distribution](distribution.md) records artifact sizes, identities and outstanding public-download/Homebrew checks. Later evidence-only documentation edits do not change these artifacts' source identity; the eventual release tag must pass its own exact-revision workflow.

The earlier [`ce75d8b` dry run](https://github.com/mbackschat/mdrun/actions/runs/43867300729) reached a Linux batch owner-loss failure after both recorded payload identities disappeared. Its final predicate combined a `released` custody snapshot with a successful listener bind, and the retained snapshot was not present in the hosted log. A bounded Linux investigation subsequently reproduced two retained-custody failures: one preserved a generic procfs parsing error; another captured a dying process with state `X` and process-group sentinel `-1`, which the parser rejected before the caller could exclude dead processes. That concrete defect poisoned unrelated group observation. The guarded correction accepts only sentinel `-1` with existing non-live states `Z`/`X`/`x`; live negative IDs and malformed records still fail closed. Kernel state is sampled before the group lookup, so this does not claim to eliminate every procfs race. The private snapshot now retains the first uncertainty reason and failure diagnostics distinguish custody state from listener availability. Exact attribution of the lost hosted snapshot and the historical F2 incident remains unknown.

The investigation also exposed two fixture allocation mechanisms. A controlled regression proved that known-address probes could bind a released reservation while its allocation mutex was still held; probes now share that gate. After eighteen complete Linux suites passed, another handoff failure prompted a targeted outbound-client control: Linux automatically assigned the released receiver port to an established client connection, which the userspace mutex cannot prevent. The allocator now excludes the observed OS automatic-port range and never reuses a candidate within the test binary, so late probes cannot claim a later fixture's endpoint. Failure diagnostics retain the endpoint, TCP state/inode and observable owner PIDs without command lines or environment. The controlled client collision fails before the fix and passes afterward; exact attribution of the earlier address-less failures remains unknown. Explicit binders in unrelated processes remain outside this process-local fixture guarantee. No test deadline was increased and no accepted invocation retry was added. Independent review accepted the correction; Rust 1.98.1 ordinary suites pass on macOS (83 unit, 86 integration) and Linux arm64 (83 unit, 90 integration), including seven Linux port guards.

All three runtime and Showboat differential jobs passed at `8eba458` in [non-publishing run 43872116655](https://github.com/mbackschat/mdrun/actions/runs/43872116655). Native macOS packaging and both Debian package installations passed. Fedora's installed executable ran, but its smoke fixture lacked `cmp`; the fixture now installs `diffutils` without adding a host/package dependency, and the final run above passes both Fedora installations. The stale wheel README assertion and metadata wording are also corrected.

## External review remediation

The independent review of the pre-rewrite source and unfinished working tree on 2026-11-16 found the session/batch slice unready. The following remediation outcomes now have discriminating guards and source/runtime qualification; the historical F2 cause remains unknown. Installed-package checks and publication retain separate gates.

| Finding | Required outcome |
| --- | --- |
| F1: batch infrastructure failures lose diagnostics and retain stale reports | Replace stale success before execution; preserve every input and admitted result in failure reports; diagnose custody startup failure and remove workspaces that never acquired custody |
| F2: observed Linux sibling-scope termination | Qualify both invariants with process/group observations: ordinary scope cleanup preserves healthy peers; uncertain cleanup stops all admitted scopes while retaining failed custody. Keep the historical cause unknown unless its missing preceding trace is recovered; repetition alone cannot establish it |
| F3: custody test port handoff race | Prevent overlapping fixture reservations through readiness and distinguish fixture admission failures from product scope failures |
| F4: JVM pending interrupts fault ordinary output | Preserve expected output/status and interrupt semantics with a focused peer regression |
| F5: help and guide contract drift | Verify reason names, exit statuses, scheduling/admission, output labels and report fields against source and executable controls |
| F6: single-session report aliasing and lost diagnostics | Reject input aliases before execution; publish reports atomically and preserve cleanup diagnostics if reporting fails |
| F7: Node protocol discrepancies | Qualify request identity, JSON/Unicode validation, fault reasons and inert empty I/O against the shared contract |
| F8: weak peer-suite oracles | Prove refused calls never invoke applications and active uncredited input fails; align applicable lifecycle controls across SDKs |
| F9: batch output limits | Document disk spool growth and input-ordered publication delays; keep these explicit in the public contract |

The review also identified maintenance risks: duplicated broker/custodian scope transitions, a large batch orchestration closure, unused standalone custody configuration in scoped execution, and unchecked empty process argv. The last two are corrected; retain independent transition validation around the remaining maintenance surfaces. Architecture/SDK guides, versioned SDK packaging, pinned preparation, release qualification gates and toolchain attribution are implemented and qualified. Registry publication alone is [deferred](DEFERRED.md); authorized GitHub/Homebrew publication retains the distribution gates.

Remediation on 2026-11-16 addresses F1 and F3–F9: failure reporting now runs outside batch orchestration, stale reports are invalidated before admission, shared atomic report publication rejects existing and dangling aliases, failed startup reaps its custodian, and bounded diagnostics cannot hold the parent on an unread pipe. SDK regressions cover interrupts, identity/framing, refusal effects and active uncredited input. The [architecture](architecture.md) and owning guides explain the implemented boundaries and limitations. Standalone custody configuration is now constructed only in standalone execution.

The earlier local remediation checkpoint passed 82 ordinary Rust unit tests, 80 ordinary integration tests, all 29 runtime-gated native integration tests, eight broker controls, Clippy, manual generation/freshness/rendering and package-asset guards. SDK peer suites then passed 51 Node, 19 JVM and 21 Python tests; independent refusal-effect mutations were rejected. The subsequent JVM lifecycle guard brings its peer suite to twenty tests. These counts describe dated checkpoints, not a substitute for exact-revision hosted qualification.

Hosted [macOS/Linux CI](https://github.com/mbackschat/mdrun/actions/runs/43853169936) and [CodeQL](https://github.com/mbackschat/mdrun/actions/runs/43853169945) pass for source revision `9c28a91` on 2026-11-16. Both platform checks and both Showboat differential jobs completed successfully, including the configured runtime, streaming and native broker controls. This qualifies the reviewed source checkpoint; it does not resolve the historical F2 cause, freeze the session API, publish SDK artifacts or complete the remaining release gates.

F2's current-invariant qualification is complete at `7ffcf4d`. Linux investigation passed 120 concurrent scope-isolation attempts with distinct observed process groups; the updated custody suite also passed 20 parallel repetitions. A controlled first-anchor suspension reproduced sibling SIGTERM only after cleanup uncertainty triggered the specified batch-wide shutdown. The strengthened guard observes a live sibling, distinct process groups, sibling termination and retained failed-scope custody; removing the global-stop transition makes it fail. The clean-stop guard separately requires healthy sibling survival. Both guards pass in the hosted runtime matrix below. This proves a legitimate alternative mechanism, not the cause of the earlier observation: its preceding event trace is unavailable. Independent review found no cross-group signal path in the audited anchors. The historical incident remains unexplained, not retrospectively fixed or proven signal misrouting.

The final lifecycle additions explicitly qualify JVM-owned threads and children: counters prove live work before failed reset and while teardown is gated; successful cleanup permits reuse. Disabling reset makes both negative controls fail. Seven custody scope tests and twenty JVM peer tests pass locally and in the hosted runtime matrix, with independent source review. The empty-argv concern has a native regression covering missing/empty executable names with and without a session marker, and normal clap usage errors replace the reproduced panic/forwarding failure.

All three runtime-check jobs in [non-publishing run 43862729035](https://github.com/mbackschat/mdrun/actions/runs/43862729035) passed at `7ffcf4da8be1ef04e1528cdec72f2fac7306b25f`: macOS 15 arm64, Ubuntu 24.04 x86_64 and Ubuntu 24.04 arm64. They covered the native host, broker/batch, terminals, three SDKs and streaming controls. This earlier checkpoint qualified runtime jobs, while the final run above additionally qualifies the completed packaging and wheel route.

Completed pre-release work also includes [complete-session measurements](performance.md), the semantic and representative [usability review](plans/usability.md), local standalone macOS archive smoke with thirteen rendered manuals, and versioned SDK archives plus a Python wheel with isolated `uv`/actual-host qualification. These earlier results did not replace the public-download and Homebrew checks now recorded in [distribution](distribution.md#published-010-checkpoint).

## Qualification after history cleanup

Earlier qualification results remain as historical narrative tied to their original revision and artifact identities. The associated GitHub Actions records were removed; those results do not qualify the rewritten revision. Fresh macOS/Linux CI, runtime controls and applicable distribution checks must pass on an identified rewritten revision before current hosted qualification is claimed. Historical completion labels below describe the earlier checkpoints.

## Ordered milestones

| Milestone | Scope | Completion evidence |
| --- | --- | --- |
| M1 — Freeze compatibility (complete) | Verified v0.6.1 source/build, finite syntax/files/metadata/HTTP inventory | [Compatibility evidence](plans/compatibility.md#completion): upstream self-comparison, discriminating negative controls, reviewed fixes guarded; cross-platform harness CI passed |
| M2 — Document CLI (complete) | Implement all pinned commands and options, source-preserving edits, cold execution, images, replay/diffs, extraction and remote streaming | Hosted qualification (historical run) at `62c60bb`: macOS/Linux behavioral differential and independent clap/preservation/HTTP controls pass; originals stay unchanged unless explicitly selected as output; no external Showboat requirement in product operation |
| M2a — Discovery (complete) | Read-only command inventory, plain-text filtering, JSON and single-block preview using the replay parser | Hosted qualification (historical run) at `cb75f36`: existing unnamed documents are discoverable; preview shows complete source and starts no command or worker; block locators match replay; native-byte filename preview passes on Linux |
| M3 — Session and SDK vertical slice (frozen candidate) | Specify and exercise binding/context identity, classification/admission, streams, failure states, credentials, reporting and cooperative ownership | Runtime matrix at `7ffcf4d` and independent contract/lifecycle review support the version-1 freeze for 0.1.0 |
| M4 — JVM and Node execution (implemented and qualified) | Native forwarding, managed session scopes, runtime SDKs, bounded scheduling, resource custody and cold routing | Packaged-cold parity, route/reuse assertions, no-retry, streaming, owned-resource, shared-exclusion and owner-loss controls pass on all three native runners at `7ffcf4d` |
| M5 — Python extension (implemented and qualified) | Implement a cooperative Python SDK/application boundary | The same runtime matrix passes parity/lifecycle controls with explicit thread, process-exit and native-extension limits; no runtime-specific host branch |
| M6 — Product qualification (0.1.0 complete) | Pin platform matrix, qualify distribution, audit dependencies/licenses and measure complete-session performance | Exact-tag workflow `43955233548`, source CI and CodeQL pass at `dc2e730`; public assets, tap publication, Homebrew and SDK consumers pass within the [recorded platform limits](distribution.md#published-010-checkpoint) |

## Document CLI and discovery checkpoint

- [x] Use clap exclusively for the seven commands/options, standard help/version/errors and `--`; independently test ordinary consumer syntax, extra/invalid arguments and no execution on usage errors.
- [x] Implement the source-spanned document parser and init/note/pop/extract, including provenance, binary/text representation and quoting; test canonical bytes and untouched noncanonical source separately.
- [x] Implement cold exec, merged capture, failures/signals, workdir and stdin behavior; verify replay/diffs and output-copy/update semantics.
- [x] Implement image validation/copying/alt/naming and HTTP form/multipart delivery with bounded timeout and nonfatal warnings, including connection failure/timeout cases.
- [x] Define narrow identity projections for extraction and remote warnings; test normal help/version independently without scrubbing arbitrary payloads. Keep preserved-source differences visible and narrowly justified.
- [x] Pass the required behavioral differential corpus on macOS/Linux plus standalone, extraction-reconstruction and source-preservation controls; document behavior and dependency/license choices.
- [x] Implement M2a inventory, plain-text filtering, JSON and read-only single-block preview using the same recognition contract. Names/tags/TUI/partial execution remain deferred.
- [x] Complete hosted M2a qualification.
- [x] Implement, qualify and freeze the session/SDK vertical slice for the 0.1.0 candidate within the [cooperative protocol and custody boundary](plans/session-protocol.md); retain explicit artifact/publication gates in the [execution checklist](plans/execution.md).

## Decisions before their gate

| Decision | Gate | Evidence to use |
| --- | --- | --- |
| Version-1 API freeze review (complete) | 0.1.0 release candidate | Independent review accepted the documented public CLI, binding, wire, reports and SDK APIs on 2026-11-16, backed by three-platform runtime controls at `7ffcf4d`; private native protocols remain revision-local |
| Upstream attribution obligations | Before reusing externally licensed code | Owner selected MIT for mdrun on 2026-11-16; retain Showboat credit and any license notices required by subsequent source reuse |
| OS/architecture versions, MSRV and binary-size budget (recorded) | M6 | [Qualified distribution matrix and measured candidate artifacts](distribution.md) |
| Release readiness and tap publication (complete) | M6, GitHub and Homebrew 0.1.0 published on 2026-11-16 | Exact-tag qualification, public-download and Homebrew checks pass within the [recorded platform limits](distribution.md#published-010-checkpoint) |

## Working discipline

Use red/green implementation and finite oracles. Review protocol/lifecycle and final compatibility claims adversarially before accepting their milestones. Keep qualification results tied to revisions and artifacts; a historical pass or configured workflow does not satisfy a new gate. Save new evidence separately from source and time comparisons alone on a near-idle host.

The document CLI, discovery and cooperative session/SDK implementation are published in 0.1.0, and the version-1 public contract is frozen. Exact-tag qualification and public-download/Homebrew checks pass within the recorded platform limits. The [execution checklist](plans/execution.md) owns those gates. [Deferred work](DEFERRED.md) stays outside active milestones until its reopening condition is met.

## Concrete lessons from related implementations

Source and feature inspection on 2026-11-16 used Runme `18a321dfdaa8f4e1eba33b28e7bf50460d9ad597` and speedrunner `9abaf508c3e039c89d1bb43542189a7dcec086c2`. No code from those projects was executed or copied. Keep lessons that improve a concrete user workflow, help fulfill an existing requirement, or prevent a plausible failure in the chosen design. The owner accepted the recommendations on 2026-11-16: the small inventory/preview becomes M2a (`list` and `preview`), existing session/reporting requirements remain, and optional extensions stay deferred. [PRODUCT](PRODUCT.md) owns accepted behavior.

| Useful feature | Benefit to mdrun | Recommendation and scope | Implemented precedent |
| --- | --- | --- | --- |
| Searchable command inventory and preview | People and coding agents can discover executable blocks, see their source file and inspect code without running it. Machine-readable inventory avoids each consumer parsing Markdown itself. | Accepted as M2a: list recognized blocks, plain-text search, JSON and preview one block. Include existing unnamed Showboat blocks without requiring a corpus rewrite. Keep inventory/preview read-only. | Runme [list with search and JSON output](https://github.com/runmedev/runme/blob/18a321dfdaa8f4e1eba33b28e7bf50460d9ad597/cmd/list.go), [print with raw output](https://github.com/runmedev/runme/blob/18a321dfdaa8f4e1eba33b28e7bf50460d9ad597/cmd/print.go) |
| Selected block or group execution | Shorten authoring/debugging cycles by rerunning a chosen part of a long document. | Whole-document selection first. Defer block selection, names and tags until a demonstrated need; earlier blocks may prepare fixtures. Any future partial verification must be labeled partial, with explicit setup expectations and no inferred dependency engine. | Runme [run selection and tags](https://github.com/runmedev/runme/blob/18a321dfdaa8f4e1eba33b28e7bf50460d9ad597/cmd/run.go) |
| Understandable acceleration status and reasons | Explain whether a tool is warm, starting or unavailable, and why a particular call used cold execution; expose a require-warm option for workflows that depend on acceleration. | Route reasons/counts and warm assertions are already required. Adapt the user-facing explanations and startup feedback without introducing a separate global status service. | speedrunner [status](https://github.com/anthonyGosme/speedrunner/blob/9abaf508c3e039c89d1bb43542189a7dcec086c2/docs/GUIDE.md#other-commands), [fallback explanation and require-fast](https://github.com/anthonyGosme/speedrunner/blob/9abaf508c3e039c89d1bb43542189a7dcec086c2/docs/GUIDE.md#why-did-a-call-run-natively) |
| Local warm/cold comparison | Let a consumer measure whether acceleration helps its own workload, with output agreement and actual routing visible alongside timings. | Useful optional interface over the existing M6 measurement work. Start with the qualification harness; add a product command only if it provides value beyond that. Unlike speedrunner's fixed version probes, document replay needs an explicitly selected repeatable workload and fixture reset. | speedrunner [demo implementation](https://github.com/anthonyGosme/speedrunner/blob/9abaf508c3e039c89d1bb43542189a7dcec086c2/client/src/main.rs#L162-L267) |

Runme's notebook/editor UI and interactive picker are useful for human-led runbooks, but are not needed for this CLI's initial migration. speedrunner's shell typing hooks, speculative warm-up and long-lived per-user daemons solve a different usage pattern; session startup can prepare our known binding without those features. Do not add a new dependency or subsystem merely to reproduce another tool's interface.

Retain the following engineering lessons because they directly affect existing requirements. They refine how those requirements are implemented and checked, without creating separate milestones.

| Material lesson | Why it matters here and proportionate application | Source |
| --- | --- | --- |
| Preserve recordings with minimal edits | Existing Showboat documents must migrate unchanged. Use targeted document edits and a small set of byte-preservation fixtures; do not introduce a general Markdown formatter or alter shell behavior. | Runme [round-trip tests](https://github.com/runmedev/runme/blob/18a321dfdaa8f4e1eba33b28e7bf50460d9ad597/document/editor/editor_test.go#L431-L495) |

Prefer simple prevention before custom handling. For example, speedrunner restores SIGPIPE before its raw native exec, whereas Rust 1.98's standard process-launch implementation [already restores the default disposition](https://github.com/rust-lang/rust/blob/1.98.0/library/std/src/sys/process/unix/unix.rs#L360-L378). This does not prove every inherited-signal case equivalent, but it removes the claimed need for a special reset on ordinary child launches. Resolve lower-level questions against the actual implementation and applicable parity cases; unconfirmed upstream defect suspicions do not add project scope.
