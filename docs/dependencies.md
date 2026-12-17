# Rust dependency choices

The installed mdrun host needs no external Rust, Go, Python, Node or JVM installation. Its document and session features use the compiled libraries listed below. This inventory explains what each dependency supplies, which evidence supports adoption, and what maintainers must recheck when changing it. These choices address demonstrated needs; they were not inherited from LOCmetry.

Runtime SDK/application dependencies are qualified separately from the native host. The developing Node and Python SDKs use only their runtimes' standard libraries; the JVM worker uses the [locked Jackson dependency](#jvm-sdk-development-dependency). Showboat is built with Go only for differential qualification, and Python scripts are development/test tooling. “Standalone” describes the host's installation requirements, not the absence of compiled libraries or the runtimes needed by document commands and workers.

## Libraries compiled into the host

| Direct library | Adopted version and publication date | Purpose |
| --- | --- | --- |
| clap | 4.6.7, 2026-09-14 | Standard argument parsing, help, version and diagnostics; handwritten CLI parsing is explicitly excluded |
| base64 | 0.23.1, 2026-08-04 | Canonical binary chunk encoding in the bounded SDK wire protocol |
| libc | 0.2.191, 2026-10-16 | POSIX descriptor transfer, signals, process custody and native group observation |
| serde | 1.0.230, 2026-12-08 | Typed binding/protocol validation and lossless native context serialization |
| serde_json | 1.0.157, 2026-12-07 | Correct JSON inventory encoding, including escaped text; avoids a custom JSON serializer |
| similar | 3.2.1, 2026-10-24 | Myers line comparison and context grouping for `sync --check` without invoking an external diff tool. Default features are disabled and the crate adds no transitive dependencies |
| time | 0.3.55, 2026-08-01 | UTC timestamp/date construction and RFC3339 output without an external date executable |
| uuid | 1.29.3, 2026-11-17 | Random v4 document identities and copied-image names |
| ureq | 3.5.2, 2026-11-12 | Native HTTP/TLS delivery; rustls enabled, unrelated compression/cookie/JSON features excluded |
| url | 2.5.8, 2026-01-05 | Correct relative redirect resolution for replayable POST bodies; ureq's default 307/308 handling differs from the required behavior |

Publication dates were checked against crates.io on 2026-12-17. The manifest pins these choices and [Cargo.lock](../Cargo.lock) pins transitives. The complete resolved graph, including development and target-specific dependencies, is subject to the [dependency policy](security.md#dependency-quarantine) before compilation.

### Adoption evidence

The [review records](../.github/dependency-exceptions.json) cover five fixes adopted on 2026-12-13.

| Release | Reason for immediate adoption |
| --- | --- |
| [serde_json 1.0.157](https://github.com/serde-rs/json/releases/tag/v1.0.157) | Fixes [nested RawValue deserialization](https://rustsec.org/advisories/RUSTSEC-2026-0650.html) and includes the [boolean map key fix](https://rustsec.org/advisories/RUSTSEC-2026-0659.html). The locked graph enables only `default` and `std` for serde_json. The source review found no boolean-keyed JSON maps in mdrun. |
| [serde, serde_core and serde_derive 1.0.230](https://github.com/serde-rs/serde/releases/tag/v1.0.230) | Replaces the yanked 1.0.229 set. Corrects compiler version requirements and an attribute emitted by the derive macro. |
| [pin-project-lite 0.2.19](https://github.com/taiki-e/pin-project-lite/blob/v0.2.19/CHANGELOG.md) | Replaces the yanked 0.2.17 transitive dependency of futures-util. The macro rejects invalid combinations of drop implementations. The complete lockfile check includes this crate even though the native mdrun build does not use it. |

The initial age audit held back eight transitive releases. Selected `rustls-webpki 0.103.16` includes the fix for [RUSTSEC-2026-0382](https://rustsec.org/advisories/RUSTSEC-2026-0382), and `webpki-roots 1.0.11` includes the fix for [RUSTSEC-2026-0381](https://rustsec.org/advisories/RUSTSEC-2026-0381). The reviewed newer releases did not justify a security exception.

Session work promoted already-locked `base64`, `libc` and `serde` versions to direct dependencies and enabled Serde's existing derive package. The complete graph was rechecked before compilation with zero age, prerelease or yanked-version violations; that promotion changed no registry package version.

### When changing the graph

Run the [dependency guard](security.md#dependency-quarantine) before compiling updated dependencies, then regenerate and review notices when locked package identities change. The checked [crate notice bundle](../THIRD_PARTY_NOTICES.txt) preserves upstream notices for the complete locked registry graph, including nested components and packages for other targets. [Distribution](distribution.md#regenerate-crate-notices-after-dependency-changes) owns reproduction, the separate exact-toolchain/musl attribution gate and final host-footprint measurement during release qualification.

## Manual generation

Manual pages come from the same clap command definitions as the executable. Development-only `clap_mangen 0.3.3` (published 2026-08-12) generates the checked pages; its sole added transitive library is `roff 1.1.1` (2026-03-28). The generator and its transitive library are test-only and are not linked into the installed host.

Both packages were checked against the live registry on 2026-11-16 before compilation, with no yanked/prerelease/age-policy violations across the final graph. Existing locked versions were preserved. Ordinary tests check page freshness; use the [usability plan](plans/usability.md) for explicit generation and rendering commands.

## JVM SDK development dependency

The [JVM SDK](../sdk/jvm/README.md) uses Jackson core `2.23.1` for streaming JSON parsing/generation, avoiding a handwritten parser and unnecessary databind/annotations dependencies. This dependency runs in the separately launched Java 21 worker. The Rust host remains standalone and starts without Java or Jackson.

### Prepare the locked dependency

The [POM](../sdk/jvm/pom.xml) exposes the exact runtime dependency. The [JVM dependency lock](../sdk/jvm/dependencies.lock.json) records its version, publication date, source URLs, hash, notices and absence of external runtime dependencies.

Before invoking Java 21 tools, the [preparation helper](../scripts/prepare_jvm.py) checks POM agreement, the [age policy](security.md#dependency-quarantine), the locked jar hash and all five bundled notices. Prepared SDK and dependency jars remain separate, with relative classpath paths and hashes in the build manifest. Preparation preserves the dependency jar unchanged, including its Apache and bundled third-party notices. Follow the [JVM SDK guide](../sdk/jvm/README.md) to prepare it for an application.

### Interpret the verification evidence

The [Jackson advisory](https://github.com/FasterXML/jackson-core/security/advisories/GHSA-qfgh-52x5-cx93) covers both 2.22.4 and 2.23.0. The [worker](../sdk/jvm/src/main/java/io/github/mbackschat/mdrun/sdk/Worker.java) decodes UTF-8 before parsing text. The reported byte-input path was not identified in this SDK. The 2.23.1 fix also protects applications using the library directly.

On 2026-12-17 the [Maven Central jar](https://repo.maven.apache.org/maven2/com/fasterxml/jackson/core/jackson-core/2.23.1/jackson-core-2.23.1.jar) matched its published SHA-256 and contained all five required notices. The [preparation guard](../scripts/prepare_jvm.py) ties early adoption to that exact version, date, digest and advisory. The ordinary age gate applies from 2026-12-28 UTC. The [preparation tests](../tests/tooling/test_prepare_jvm.py) reject altered review evidence during the waiting period.
