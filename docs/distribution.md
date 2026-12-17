# Distribution and releases

[Download the latest release](https://github.com/mbackschat/mdrun/releases/latest) for native packages and all three SDKs. The release records below identify the exact versions and platforms covered by installation and consumer checks.

The owner selected public GitHub hosting, MIT licensing, Homebrew and Linux packages, and authorized publication on 2026-11-16 after the earlier pre-release hold. Each version tag must pass its complete release workflow before GitHub assets are published; Homebrew publication and installation retain the checks below.

| Reader task | Start here |
| --- | --- |
| Check whether an intended package fits your system | [Targets and artifacts](#targets-and-artifacts) |
| Pin the SDK used by your application | [SDK consumption guide](sdk-distribution.md); select a published version and its reviewed digests |
| Inspect the qualified candidate | [Artifact sizes and identities](#candidate-artifact-sizes) |
| Reproduce a package as a maintainer | [Local build and packaging](#build-and-package-locally) |
| Publish an authorized release | [Release gates](#before-the-first-release), then [publication and Homebrew](#publish-and-update-homebrew) |

## Published 0.4.2 checkpoint

GitHub published [0.4.2](https://github.com/mbackschat/mdrun/releases/tag/v0.4.2) on 2026-12-17 at 01:49:33 UTC from `dc1b38ab62077aab3481c3511e5ed1e4e52dabb8`. [Source CI](https://github.com/mbackschat/mdrun/actions/runs/49951830451), [CodeQL](https://github.com/mbackschat/mdrun/actions/runs/49951830361), the [packaging dry run](https://github.com/mbackschat/mdrun/actions/runs/49951831917) and the [tag workflow](https://github.com/mbackschat/mdrun/actions/runs/49953064730) passed on attempt 1.

All 17 public downloads matched the tag artifacts and GitHub’s SHA-256 digests. All 15 entries in `SHA256SUMS` passed. Each native archive contained all 14 manuals, the license and both notice files. The [published formula](https://github.com/mbackschat/homebrew-tap/commit/36d27bc589abf69f1412931387624757d9677307) matched the release asset byte for byte. Both candidate and public Homebrew checks passed on all three platforms, including installation, audit, testing and removal.

| Target | Executable bytes | Archive bytes | Unpacked file bytes |
| --- | ---: | ---: | ---: |
| macOS arm64 | 4,467,664 | 2,667,985 | 22,942,856 |
| Linux x86_64 | 5,460,912 | 2,984,503 | 23,936,104 |
| Linux arm64 | 4,723,080 | 2,817,802 | 23,198,272 |

All native archive paths and modes matched the dry run. The only file-content difference was in the Linux arm64 executable. Of 21 differing bytes, 20 were the GNU build ID and one was the GCC package revision in `.comment`. The build records show Ubuntu GCC 13.3.0 packages ending in `24.04.2` for the dry run and `24.04.1` for the tag. Code sections matched. Use the published [checksums](https://github.com/mbackschat/mdrun/releases/download/v0.4.2/SHA256SUMS) when pinning downloads.

The public preparation helper verified the JVM, Node and Python SDK downloads on macOS arm64. The wheel check used `uv` to install the 13,703-byte Python wheel directly from the release. All four SDK installations passed the same checks through the published host. Two cold calls started zero workers. Two required-warm calls reused one worker. All eight sessions reported clean cleanup.

A local cold owner-loss fixture once timed out waiting for the author’s configuration path. The original stderr was lost. An injected early exit reproduced that diagnostic gap and now reports host status and stderr. The timeout did not recur in the subsequent local suite or hosted checks. Its cause and the [earlier publication timeout](PLAN.md#open-simplification-findings) remain unconfirmed.

## Published 0.4.0 checkpoint

GitHub published [0.4.0](https://github.com/mbackschat/mdrun/releases/tag/v0.4.0) on 2026-12-13 at 21:38:46 UTC from `5604ce488470a1b87350ffa42d167acea0581011`. [Source CI](https://github.com/mbackschat/mdrun/actions/runs/49165976485), [CodeQL](https://github.com/mbackschat/mdrun/actions/runs/49165976350), the [packaging dry run](https://github.com/mbackschat/mdrun/actions/runs/49165976240) and the [tag workflow](https://github.com/mbackschat/mdrun/actions/runs/49166677354) passed on attempt 1.

All 17 public downloads matched the tag workflow’s assembled files and GitHub’s SHA-256 digests. All 15 entries in `SHA256SUMS` passed. Each native archive matched its dry-run candidate across all 20 paths, permissions and file contents. All three executables fit the 8 MiB budget.

| Target | Executable bytes | Archive bytes | Unpacked file bytes |
| --- | ---: | ---: | ---: |
| macOS arm64 | 4,583,440 | 2,708,287 | 23,055,037 |
| Linux x86_64 | 5,428,144 | 2,975,135 | 23,899,741 |
| Linux arm64 | 4,526,472 | 2,748,876 | 22,998,069 |

Each native archive includes the license (1,073 bytes), crate notices (1,213,528 bytes) and toolchain notices (17,101,360 bytes). The JVM, Node and Python SDK archives are 601,049, 10,166 and 12,594 bytes respectively.

The [published Homebrew formula](https://github.com/mbackschat/homebrew-tap/commit/9a8d5a9120e9fb788391cfdd9598ab24e75bca86) matches the release asset byte for byte. Candidate and public installations passed strict audit, installation, `brew test`, binary hash verification, checks for all three notices and 14 linked manuals, and removal on macOS 15 arm64 and Ubuntu 24.04 x86_64 and arm64. The dry run seeded the Homebrew cache with the assembled archive. The tag workflow fetched each archive from the public release.

On macOS arm64, the public `prepare_sdk.py --download` verified all three SDKs with Python 3.15. The public SDK archives and the 13,704-byte wheel passed cold and required-warm consumer checks through the published host. Direct wheel installation used `uv` 0.13.12 and Python 3.12 with SHA-256 `c7afea6c1aeb5a0c72a0d97aef11a6e75e48438aea98636fa15ec51b8f591dd0`.

## Published 0.3.0 checkpoint

GitHub published [0.3.0](https://github.com/mbackschat/mdrun/releases/tag/v0.3.0) on 2026-12-13 at 19:44:46 UTC from `c883d61c83a2e1987822784c517dd95acb191520`. [Source CI](https://github.com/mbackschat/mdrun/actions/runs/49151591196), [CodeQL](https://github.com/mbackschat/mdrun/actions/runs/49151591061) and the [packaging dry run](https://github.com/mbackschat/mdrun/actions/runs/49151590532) passed on attempt 1. The [tag workflow](https://github.com/mbackschat/mdrun/actions/runs/49152526668) passed on attempt 3 with the original deadlines and assertions.

| Earlier check | Observed failure | Evidence limit |
| --- | --- | --- |
| Local macOS custody test | Rebinding the listener after the anchor exited returned `AddrInUse`. The focused test and full suite passed on retry. | No port owner was captured. |
| [Tag attempt 1](https://github.com/mbackschat/mdrun/actions/runs/49152526668/attempts/1) | Linux x86_64 failed to rebind a test reservation during handoff. On macOS, the Java 25 malformed-frame test observed EOF before the expected fault for an empty request ID. | The fixture alone exercised the Linux bind. The JVM worker sends faults on a best-effort basis. Neither log establishes the cause. |
| [Tag attempt 2](https://github.com/mbackschat/mdrun/actions/runs/49152526668/attempts/2) | The Linux x86_64 unread-stdout fixture recorded 694 ms of replay against a 500 ms document budget, `session_deadline` and clean cleanup. | The fixture missed its precondition for isolating publication. This does not explain the [historical timeout](PLAN.md#open-simplification-findings). |

All 17 public files matched the tag workflow’s assembled files and GitHub’s SHA-256 digests. All 15 entries in `SHA256SUMS` passed. Each native archive matched its dry-run candidate across all 20 paths, permissions and file contents. All three executables fit the 8 MiB budget.

| Target | Executable bytes | Archive bytes | Unpacked file bytes |
| --- | ---: | ---: | ---: |
| macOS arm64 | 4,400,720 | 2,612,530 | 22,859,131 |
| Linux x86_64 | 5,141,424 | 2,855,896 | 23,599,835 |
| Linux arm64 | 4,460,936 | 2,702,049 | 22,919,347 |

Each native archive includes the license (1,073 bytes), crate notices (1,202,401 bytes) and toolchain notices (17,101,360 bytes). The JVM, Node and Python SDK archives are 600,964, 10,166 and 12,594 bytes respectively.

The [published Homebrew formula](https://github.com/mbackschat/homebrew-tap/commit/8fbc26eaab0632ea65c08a3fdd05e7e78e5c3381) matches the release formula byte for byte. The candidate and public archives passed strict audit, installation, `brew test`, binary hash verification, checks for all three notices and 14 linked manuals, and removal in isolated macOS and Debian 12 arm64 installations. Both fetched the public release directly. Linux x86_64 passed strict formula audit and native package checks. Homebrew installation on x86_64 was not tested.

The public `prepare_sdk.py --download` verified all three SDKs with Python 3.15. The assembled SDKs passed cold and required-warm consumer checks through the packaged host. Direct installation of the 13,705-byte wheel with `uv` 0.13.12 and Python 3.12 passed the same checks. Its SHA-256 is `0e92a59f490a0543b4cc515474f81a807b447bfb62ae2d1f05a2db02a5738a42`.

## Published 0.2.0 checkpoint

GitHub published [0.2.0](https://github.com/mbackschat/mdrun/releases/tag/v0.2.0) on 2026-12-13 at 16:00:57 UTC from `6d6407143beec8ae0c9a2d837f28f47610fafc38`. [Source CI](https://github.com/mbackschat/mdrun/actions/runs/49129907867), [CodeQL](https://github.com/mbackschat/mdrun/actions/runs/49129907865), the [packaging dry run](https://github.com/mbackschat/mdrun/actions/runs/49129907340) and the [tag workflow](https://github.com/mbackschat/mdrun/actions/runs/49130698123) passed on their first attempts. The tag qualified the native runtimes, including Java 21 and 25, Showboat comparisons, Linux package installs and SDK consumers before publication.

All 17 public downloads matched GitHub’s SHA-256 digests and all 15 entries in `SHA256SUMS` passed. Each native archive matched its dry-run candidate across all 20 paths, permissions and file contents. All executables fit the 8 MiB budget.

| Target | Executable bytes | Archive bytes | Unpacked file bytes |
| --- | ---: | ---: | ---: |
| macOS arm64 | 4,367,664 | 2,597,409 | 22,819,707 |
| Linux x86_64 | 5,108,656 | 2,840,618 | 23,560,699 |
| Linux arm64 | 4,460,936 | 2,690,676 | 22,912,979 |

Each archive includes the license (1,073 bytes), crate notices (1,202,401 bytes) and toolchain notices (17,101,360 bytes). The JVM, Node and Python SDK archives are 600,960, 10,159 and 12,590 bytes respectively.

The [published Homebrew formula](https://github.com/mbackschat/homebrew-tap/commit/0501918886c379b9d567eff60a861ffb472e60b1) matches the release formula byte for byte. Both the candidate and the published archives passed strict audit, installation, `brew test`, checks for all three notices and 14 linked manuals, binary hash verification and removal in isolated macOS and Debian 13 arm64 installations. macOS fetched the final archive from its public URL. Debian used the independently verified public archive in Homebrew’s cache after a connection timeout. Linux x86_64 passed formula audit and native package checks. Homebrew installation on x86_64 was not tested.

The published `prepare_sdk.py --download` verified all three SDK archives with Python 3.15. Each SDK and the downloaded Python wheel passed cold and required-warm checks through the published host. The 13,705-byte wheel has SHA-256 `4587d87dff1814796bef1ad005c7430ff9df6d45b3a5ab42cc09a15a97dd1a35`.

After initial connection timeouts, direct GitHub wheel installation passed on retry on 2026-12-13 with both `uv` 0.13.6 and 0.13.12. The [wheel consumer check](../packaging/qualify_python_wheel.py) used `--release`, disabled caching and verified the pinned hash in separate Python 3.12 environments on macOS arm64. Each installation passed two cold calls with zero workers and two required-warm calls with one worker through the published host. Both sessions cleaned up successfully in each environment.

## Published 0.1.0 checkpoint

GitHub published [0.1.0](https://github.com/mbackschat/mdrun/releases/tag/v0.1.0) on 2026-11-16 at 21:21:07 UTC from `dc2e730cf406fcbb168892ac9a17d41082720ee3`, with seventeen public assets. The [tag workflow 43955233548](https://github.com/mbackschat/mdrun/actions/runs/43955233548) passes on attempt 2: all three native runtime, Showboat differential and native-build jobs, Linux package installation/removal, SDK archive/wheel consumption, assembly and publication complete successfully. The first attempt could not allocate the macOS build runner; the exact-revision runtime and differential checks passed. Separate [source CI 43955204636](https://github.com/mbackschat/mdrun/actions/runs/43955204636) passes on attempt 2 after an initial Maven HTTP 429 download failure, and [CodeQL 43955204572](https://github.com/mbackschat/mdrun/actions/runs/43955204572) passes for the same revision.

The Homebrew formula is published in [tap commit `8605f52`](https://github.com/mbackschat/homebrew-tap/commit/8605f52); its fetched public contents match the release's `mdrun.rb` byte for byte. A forced public-URL fetch, installation, `brew test`, strict audit, three notices, all thirteen linked manuals and removal pass on macOS arm64. The installed executable has SHA-256 `195a7193e0e1e5bdf70c92444def45ffdd459ea46a35f742b9122bddc4672254`. Native Debian 13 arm64 passes installation/test/audit, notices, thirteen manuals and removal using a checksum-verified archive cache because the container has no outbound network. Independently downloaded public payloads match that tested input. Actual Homebrew installation is qualified on these two ARM64 systems; Linux x86_64 has native-package/runtime qualification and formula audit.

Independent public-asset audit verifies all seventeen assets and all fifteen `SHA256SUMS` entries. Each native archive's nineteen paths, modes and file bytes match its tested candidate; the final formula retains the tested recipe with only the three archive hashes changed. The public `prepare_sdk.py --download` route verifies all three SDK archives against pinned SHA-256 values. Each archive consumer passes two cold calls with zero workers and two required-warm calls with one worker and clean cleanup through the published host. The Python `uv --release` wheel consumer passes the same route, reuse, output and cleanup controls through the real GitHub download URL.

### Published artifact sizes

| Target | Stripped executable bytes | Compressed native archive bytes | Unpacked regular-file bytes |
| --- | ---: | ---: | ---: |
| macOS arm64 | 4,218,416 | 2,545,920 | 22,642,831 |
| Linux x86_64 | 5,006,256 | 2,795,761 | 23,430,671 |
| Linux arm64 | 4,329,864 | 2,645,232 | 22,754,279 |

All three executables remain below the 8 MiB budget. The published Python wheel is 13,714 bytes, SHA-256 `b8efc3333118805574a91579e6372f2fcdeafea9a581e241424f2a78d22c84c3`. These identify the published assets; the older candidate sizes below remain historical evidence.

## Targets and artifacts

Choose a native artifact by operating system and CPU architecture. The host itself needs no separately installed application runtime: Linux packages pass the static-linkage gate, while the macOS executable uses system libraries. Interpreters and cooperative workers used by a document still need their own runtimes.

| Target | Runner | Artifacts |
| --- | --- | --- |
| `aarch64-apple-darwin` | macOS 15 / Apple Silicon | Native `.tar.gz`; Homebrew archive URL |
| `x86_64-unknown-linux-musl` | Ubuntu 24.04 / x86_64 | Static `.tar.gz`, `.deb`, `.rpm`; Homebrew archive URL |
| `aarch64-unknown-linux-musl` | Ubuntu 24.04 ARM64 | Static `.tar.gz`, `.deb`, `.rpm`; Homebrew archive URL |

The initial supported platform baseline is Apple Silicon with macOS 15 or later, and x86_64/ARM64 Linux with Debian 13 or Fedora 43 packages. Ubuntu 24.04 is the native Linux qualification/build host. Older operating systems are outside the qualified matrix. Intel macOS and Windows have no release artifact in this matrix.

### Runtime combinations exercised

The earlier successful runtime jobs at [`f643259`](https://github.com/mbackschat/mdrun/actions/runs/43874321121) on 2026-11-16 observed the following versions. These are concrete tested combinations, not a claim that arbitrary later runtimes or application adapters inherit qualification. Current candidate source and artifact evidence is recorded below and in the [execution checklist](plans/execution.md).

| Native qualification host | JVM | Node | Python |
| --- | --- | --- | --- |
| macOS 15.8.2, arm64 | Temurin 21.0.13+9 | 26.10.0 | CPython 3.15.2 |
| Ubuntu 24.04.5, x86_64 | Temurin 21.0.13+9 | 26.10.0 | CPython 3.12.3 |
| Ubuntu 24.04.5, arm64 | Temurin 21.0.13+9 | 26.10.0 | CPython 3.12.3 |

### How maintainers qualify these artifacts

[CI](../.github/workflows/ci.yml) invokes the reusable [source qualification workflow](../.github/workflows/qualification.yml) on all three native runners. It covers formatting, Clippy, Rust tests, native broker/batch and Node/JVM/Python session controls, bounded streaming, controlling terminals and the pinned Showboat differential. Every checkout uses the triggering `github.sha`.

Source CI builds the JVM SDK and the cold and warm application jars once per platform with JDK 21. It is configured to run those jars on Temurin 21 and 25, checking the worker protocol, character output, native sessions and bounded streaming. The output checks also compile example adapters with each JDK using `--release 21`. The two [fixture manifests](../tests/runtime/jvm/prepare.py) record distinct runtime identities. Release packaging continues to use JDK 21.

The [source workflow](../.github/workflows/qualification.yml) runs the Showboat comparison on the same runner that built each host. Each platform can proceed as soon as its own checks finish. The ordinary Rust suite runs in two disjoint groups. The port, custody and short-budget publication tests run serially away from other tests spawning children. This reduces scheduling contention and the opportunity for a child to inherit a listener between fork and exec. The deadlines and assertions stay in effect.

The [release workflow](../.github/workflows/release.yml) separates source checks from packaging. Native jobs still check dependency policy and attribution before building. They verify the extracted binaries and test installed Linux packages inside Debian and Fedora containers.

| Trigger | Required source qualification | Homebrew input |
| --- | --- | --- |
| Relevant pull request or manual dispatch on `main` | Separate CI on the exact revision | Assembled candidate |
| Manual dispatch on another ref | Source workflow in the same run | Assembled candidate |
| Version tag | Source workflow in the same run, required before publication | Public download after GitHub publication |

Only a version tag publishes. Confirm both the source CI and packaging results for the same candidate commit before tagging. A previous branch result cannot qualify a tag. A failed post-publication installation check blocks updating the tap. It leaves the GitHub release in place.

## Candidate artifact sizes

All three native builds, SDK consumption and asset assembly in [non-publishing run 43896063039](https://github.com/mbackschat/mdrun/actions/runs/43896063039) pass for source `bbe19d93a4d73ed96cd5d62f901fe05ec285f10b` with Rust 1.98.1. All three native runtime and Showboat differential suites also pass for that exact revision in [source CI 43896061768](https://github.com/mbackschat/mdrun/actions/runs/43896061768). The assembled `release-assets` Actions artifact contains seventeen files. All fifteen `SHA256SUMS` entries, three build identities, attribution hashes and formula contents were independently verified. Each native archive preserves the license, notices and all thirteen maintained man pages. These remain CI artifacts awaiting publication; later documentation edits do not change their recorded source identity.

| Target | Stripped executable bytes | Compressed native archive bytes | Unpacked regular-file bytes |
| --- | ---: | ---: | ---: |
| macOS arm64 | 4,201,904 | 2,537,750 | 22,603,197 |
| Linux x86_64 | 4,998,064 | 2,788,530 | 23,399,357 |
| Linux arm64 | 4,329,864 | 2,639,037 | 22,731,157 |

The artifact workflow's overall conclusion is `cancelled`: after the successful artifact and runtime jobs, its duplicate macOS differential was still waiting for a runner and was cancelled. That exact-revision differential passed in source CI. This does not bypass the complete workflow required for a future release tag.

For release review, use **8 MiB per stripped executable** as the initial size budget. It provides headroom above the measured largest target; revisit it explicitly when product requirements justify growth. The budget covers the host, so record SDK/archive sizes and notice payloads separately.

Unpacked totals sum ordinary file contents and exclude filesystem allocation overhead. The conservative toolchain notice bundle accounts for most of that payload. Independent inspection finds only `libSystem` and `libiconv` dependencies on macOS; both Linux ELF executables have neither an interpreter segment nor dynamic `DT_NEEDED` entries.

The candidate Python wheel is 12,771 bytes, SHA-256 `d7d5d9c47a5f790f0923ff2317c46eb4b3bc76697e30a1aa0b85794375653c12`. Hosted `uv` 0.13.6 installs version 0.1.0 into an isolated application environment and passes all four installation/refusal controls. The JVM, Node and Python archive consumers and the wheel consumer each produce two successful cold calls with zero workers and two successful required-warm calls with one reused worker and clean cleanup through the same run's packaged host. Actual versioned public-download URLs remain a post-publication check.

## Before the first release

Complete these gates and retain exact-revision evidence for each release. The [0.1.0 checkpoint](#published-010-checkpoint) records completed publication and public-download/installation checks with their platform limits; historical candidate checks alone do not establish a successful release.

1. Complete the applicable [product qualification](PLAN.md) and retain passing compatibility/runtime/platform evidence before claiming supported warm execution or migration readiness.
2. Pass the document smoke scenario against extracted archives, installed Linux packages and Homebrew on supported targets. Local helper success and configured CI are not installation evidence.
3. Pass the checked crate and [toolchain attribution](../packaging/toolchain.json) gates. Toolchain attribution verifies the exact compiler source identity and upstream runtime notices before packaging; crate notices alone do not satisfy it. Retain credit for Showboat's idea in the README.
4. Confirm the release tag matches `Cargo.toml` and `Cargo.lock`, record the version's changes in the changelog, and verify the current commit's CI and packaging dry run.
5. Review per-target build records against the executable size budget; retain archive/notice sizes separately.
6. Check that the GitHub author email is `mbackschat@mail.de` before pushing. A version tag is the explicit publication trigger; manual dispatch never publishes.

Before tagging, require all three candidate Homebrew jobs to pass. The [Homebrew verifier](../packaging/verify_homebrew.py) checks the rendered formula against the template and checksums, then places the verified native archive in Homebrew’s cache. On a tag it fetches the published archive through Homebrew and compares it with the assembled artifact. Both paths run strict audit, installation, `brew test`, binary hash, linked manual and notice checks, then uninstall and check the links are gone. Verify the remaining public downloads and their identities separately.

To reproduce a single platform check, download the run’s `release-assets` artifact into `dist` in the matching checkout. In a disposable Homebrew installation without mdrun or the tap, run `python3 packaging/verify_homebrew.py dist`. Add `--public` after publication. The command creates a temporary local tap and installs dependencies. Use a disposable runner because Homebrew can retain dependencies and cache entries.

## Build and package locally

This workflow is for maintainers producing candidate packages. Consumers do not need Rust, Python, Docker or package-building tools to run the installed host. The helper scripts require Python 3.11+ for development only.

### Create a native archive

Install a supported native target in the Rust toolchain, build it, and generate its toolchain attribution before creating the archive. For example, on Apple Silicon:

```sh
rustup toolchain install 1.98.1 --profile minimal
rustup run 1.98.1 cargo build --release --locked --target aarch64-apple-darwin
rustup run 1.98.1 python3 packaging/toolchain.py generate
python3 packaging/distribution.py archive aarch64-apple-darwin dist
python3 -m unittest discover -s packaging -p 'test_*.py'
```

Archives include the binary, README, changelog, MIT license, [third-party crate notices](../THIRD_PARTY_NOTICES.txt), generated `TOOLCHAIN_NOTICES.txt` and every generated [man page](man/) under `share/man/man1/`. The archive helper requires `mdrun.1` and refuses missing inputs, unsupported targets, invalid versions and an existing destination. Cargo's Linux package metadata lives in [Cargo.toml](../Cargo.toml); the release workflow pins the package-building tools and checks actual installation.

### Check installed documentation

Homebrew installs the root and command pages through `man1`; Linux packages install them under `/usr/share/man/man1/`. Use `man mdrun` or, for example, `man mdrun-session` after installation. For an extracted archive, add its `share/man` directory to your man-page search path or open a page directly with `man /absolute/archive/share/man/man1/mdrun.1`. Linux installation checks require every generated page, accepting the package builder's compressed `.1.gz` form as well as `.1`.

Installation checks account for minimal-image policies without weakening the required assets:

| Fixture | Required adjustment and boundary |
| --- | --- |
| Debian slim | Its default dpkg policy discards almost all manuals and documentation, including custom notice files. The qualifier overrides the filter for mdrun's paths. User systems that deliberately exclude documentation must adjust their own policy to install those files. |
| Fedora | Its minimal image omits `cmp`, which the smoke test uses to verify document preservation. The fixture installs `diffutils`; it is a test prerequisite, not an mdrun package dependency. |

Actual Debian and Fedora installation, standalone smoke, notices/manuals and removal pass for both Linux architectures in the candidate run. Failed install checks retain built native artifacts for diagnosis; publication still requires the complete job to succeed.

### Regenerate crate notices after dependency changes

The [notice helper](../packaging/notices.py) preserves upstream license/notice texts from checksum-verified crate archives, including nested component notices. Its checked bundle conservatively covers the complete lockfile, including build-only and other-target dependencies; it does not claim every listed crate is linked. CI checks the inventory against Cargo.lock and the bundle hash.

When dependencies change, generate fresh full Cargo metadata, then run `python3 packaging/notices.py generate --metadata /path/to/metadata.json` and review the selected notice files and license declarations. Run `check --metadata /path/to/metadata.json` to additionally reproduce the bundle from cached upstream archives. Toolchain/runtime attribution has its own inputs and gate below.

### Verify the exact toolchain and linked runtime

The project declares Rust 1.98 as its minimum supported Rust version and qualifies builds with the exact Rust 1.98.1 patch release (`48a229ceaefd4985c50990b14116b6d856af0985`); this is an accepted build baseline, not a claim that every older compiler fails. The patch fixes the upstream [vtable miscompilation](https://doc.rust-lang.org/releases.html#version-1981-2026-09-03). CI and release builds pin it rather than following `stable`.

[Toolchain attribution](../packaging/toolchain.py) verifies `rustc -Vv` and hashes of the official installed Rust copyright documents/license texts against the [audited inventory](../packaging/toolchain.json). The generated `TOOLCHAIN_NOTICES.txt` stays outside Git and is required in each native archive and installed package; stable Homebrew installs retain it too.

The bundle preserves complete upstream standard-library and toolchain HTML documents verbatim, their license texts, the additional [compiler-builtins license](https://github.com/rust-lang/rust/blob/48a229ceaefd4985c50990b14116b6d856af0985/library/compiler-builtins/LICENSE.txt), and musl copyright/source notice blocks, including architecture-specific Arm and math notices. It conservatively includes build-only and other-target entries without asserting that all are linked. This follows Rust's [distribution copyright contract](https://github.com/rust-lang/rust/blob/48a229ceaefd4985c50990b14116b6d856af0985/COPYRIGHT).

Linux attribution uses musl 1.2.5 from the original checksum-pinned release archive. The pinned Rust [build recipe](https://github.com/rust-lang/rust/blob/48a229ceaefd4985c50990b14116b6d856af0985/src/ci/docker/scripts/musl-toolchain.sh) uses that version with its recorded musl-cross-make revision and security patches. Reproduce retained notices with `python3 packaging/toolchain.py check --musl-archive /path/to/musl-1.2.5.tar.gz` under Rust 1.98.1. A compiler, upstream-notice or musl-source change requires explicit inventory review; mismatches stop packaging.

Each published `mdrun-build-TARGET.json` must tie the source revision, compiler identity, executable digest, attribution digest and installed target standard-library/runtime input hashes to the released asset. These hashes identify supplied inputs conservatively; they do not establish linker reachability.

Linux builds install Ubuntu `musl-tools` and select `musl-gcc` for target C/assembly compilation, including the TLS library. The final link explicitly uses Rust's self-contained runtime; a linker-map guard rejects libc archives outside the audited Rust sysroot. Build records retain the C compiler/package versions separately from linked runtime hashes. Installing the Rust target alone does not install that C compiler, as the initial release dry run demonstrated on both Linux architectures.

### Verify behavior through the installed executable

The shared [package smoke scenario](../packaging/smoke.sh) runs the installed executable with an empty environment and PATH, using explicit system interpreter/command paths for the recorded program. It creates a document, adds a note, records literal output and verifies it; changed input must then fail verification without editing the document. An independent guard rejects a version-only stub.

The release workflow passes this scenario against each candidate archive and installed Linux package. Homebrew's test implements the same author/replay/mismatch checks; actual 0.1.0 installation evidence is recorded in the [published checkpoint](#published-010-checkpoint).

## Publish and update Homebrew

An authorized version tag triggers publication; all release builds must pass before GitHub publication. The workflow publishes three native archives, both Linux package formats for both architectures, Node/JVM/Python SDK archives, a standard Python wheel, the standalone `prepare_sdk.py` helper, per-target build identity records, `SHA256SUMS` and a rendered `mdrun.rb` formula. It does not modify another repository or require tap credentials in this repository.

SDK consumption is a separate release gate. Qualification installs each archive by explicit version and SHA-256 into an isolated directory outside the checkout, then runs an independent cold application and actual cold/required-warm sessions through the packaged host. The Python wheel additionally passes `uv` installation and hash-refusal controls, plus actual cold/required-warm sessions from an isolated application environment. The [SDK consumption guide](sdk-distribution.md) explains pinned local and CI preparation. SDK registry publication remains deferred.

The [Homebrew template](../packaging/homebrew/mdrun.rb) uses prebuilt archives for stable installs and Rust only for `--HEAD` builds. The [distribution helper](../packaging/distribution.py) requires exactly one valid digest for every native archive before rendering it. For an authorized, qualified release:

1. Copy the generated `mdrun.rb` into `Formula/mdrun.rb` in `mbackschat/homebrew-tap`.
2. Review its version, URLs and digests.
3. Confirm the tag’s public Homebrew checks passed on all supported systems and compare the formula byte for byte with the release asset.
4. Publish the tap update separately. The verifier never pushes to the tap.

Homebrew can trust individual formulae without trusting the entire tap. On Homebrew 7.0.14, the fully qualified `brew install mbackschat/tap/mdrun` grants trust for that formula, and uninstalling it removes that trust entry unless the whole tap is trusted. For an audit or inspection before installation, use `brew trust --formula mbackschat/tap/mdrun` if Homebrew refuses to load it. Existing trust for another formula in the same tap does not cover mdrun.

For a published formula, install with `brew install mbackschat/tap/mdrun`. Linux users may alternatively download the matching archive or install the `.deb`/`.rpm` package from [GitHub Releases](https://github.com/mbackschat/mdrun/releases). Verify the selected release's checksums before installation.

## Name and registry scope

The owner explicitly retained `mdrun` on 2026-11-16 after checking that another Rust Markdown tool uses the name. The crates.io name is occupied; Cargo registry publication remains disabled. GitHub ownership and the personal Homebrew tap provide scoped distribution names. PyPI and npm also have unrelated `mdrun` packages; installation instructions must point to this repository/tap rather than those registries. This decision does not claim exclusive ownership of the generic command name.
