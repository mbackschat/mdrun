# Dependency and repository security

Review dependency changes before compiling them. Rust build scripts and procedural macros can execute during tooling as well as during a normal build. This page explains the adoption checks, how to review fixes and which repository controls detect known vulnerabilities and leaked credentials.

The 14-day quarantine applies to Rust feature releases. Adopt verified security fixes promptly. Reviewed releases containing only corrections, including compatibility and soundness fixes, can also be adopted immediately. Every direct and transitive crate must be stable and non-yanked. Every update requires review.

## Dependency quarantine

For a new or updated Rust dependency, run the standard-library-only [policy guard](../scripts/dependency_policy.py) before compiling any dependency code:

```sh
python3 scripts/dependency_policy.py
```

The guard checks every registry version in [Cargo.lock](../Cargo.lock) against crates.io publication dates and yank status. It rejects prereleases and unreviewed dependency sources, and fails if registry evidence cannot be obtained. CI, release builds and Rust CodeQL extraction run it before dependency build code can execute. A version proposed by an update tool still needs this complete-lockfile check: dependency resolution and security fixes can introduce versions beyond the update being proposed.

[Dependabot](../.github/dependabot.yml) checks Cargo, GitHub Actions and the JVM SDK's Maven manifest weekly. Cargo proposals cover direct and transitive dependencies. The [default GitHub cooldown](https://docs.github.com/en/code-security/reference/supply-chain-security/dependabot-options-reference#cooldown) controls Cargo version proposals and excludes security updates. The repository guard controls adoption. Maven retains its separate 14-day cooldown and [SDK lock](../sdk/jvm/dependencies.lock.json) checks.

The JVM preparation helper enforces 14 full days after the publication date. The [reviewed Jackson security fix](dependencies.md#interpret-the-verification-evidence) has a narrow exception for its exact Maven artifact. Review and remove that exception and its test at the next Jackson upgrade.

### Review a fix before the feature waiting period ends

1. Check the upstream changes since the locked version. A patch number or a pull request label alone cannot establish what changed. Treat a release that introduces features as a feature release unless it carries a verified security fix. Unclassified releases wait until reviewed or 14 days old.
2. Record each younger fix in [dependency-exceptions.json](../.github/dependency-exceptions.json) with its exact `name`, `version`, `kind`, HTTPS `reviewed_change` URL, `rationale`, `tests` and inclusive UTC `expires` date covering the day it reaches 14 days. Use `fix` for corrections only. Use `security` for a verified security fix and include its HTTPS `advisory` URL. Check whether the affected code is enabled in mdrun.
3. Run the guard before compiling, review the [crate notices](distribution.md#regenerate-crate-notices-after-dependency-changes) and run the applicable tests. Remove obsolete entries when updating the inventory. Once a version reaches 14 days the guard ignores its review entry.

The guard checks the fields and scope of a review. Maintainers verify its evidence. No entry permits a yanked version or prerelease. The [dependency inventory](dependencies.md) records the current choices.

## Automated checks

Use these controls together: each detects a different class of problem and has a narrower boundary than a general safety guarantee.

| Control | Coverage and boundary |
| --- | --- |
| [CodeQL](../.github/workflows/codeql.yml) | Analyzes Rust, Python, JavaScript and Java on pull requests, pushes to `main`, a weekly schedule and manual dispatch. Rust uses the supported `none` build mode; [extraction still executes build scripts and procedural macros](https://docs.github.com/en/code-security/reference/code-scanning/codeql/build-options-for-compiled-languages#building-rust), so the quarantine guard runs first. Java uses source analysis without a compilation step. |
| [Dependency review](../.github/workflows/dependency-review.yml) | Rejects pull requests introducing known vulnerabilities of any severity in runtime, development or unknown scopes. GitHub's [dependency review](https://docs.github.com/en/code-security/concepts/supply-chain-security/dependency-review) includes lockfile transitives; it detects known vulnerable dependencies, not arbitrary malicious packages. |
| Dependabot alerts and security updates | Alerts on known vulnerabilities in the repository dependency graph and proposes fixes immediately, including outside the weekly version-update schedule. |
| Secret scanning and push protection | Detects supported secret patterns and blocks matching pushes; rotate a leaked credential when an alert identifies it. |

Workflow files configure checks; passing hosted runs establish that they actually execute. Require the dependency-review check in repository branch protection if it must block merges. No automatic merge rule is configured here.

## Repository settings

Repository administrators enable the account-side controls under **Settings → Advanced Security**. Keep the dependency graph, Dependabot alerts, Dependabot security updates, secret scanning and push protection enabled. Use the committed CodeQL workflow as advanced setup; do not configure a duplicate default CodeQL setup.

For automation, use GitHub's [repository API](https://docs.github.com/en/rest/repos/repos):

| Control | Request |
| --- | --- |
| Dependency alerts and graph | `PUT /repos/{owner}/{repo}/vulnerability-alerts` |
| Security-fix pull requests | `PUT /repos/{owner}/{repo}/automated-security-fixes` |
| Secret scanning | `PATCH /repos/{owner}/{repo}` with `security_and_analysis.secret_scanning.status` set to `enabled` |
| Secret-scanning push protection | `PATCH /repos/{owner}/{repo}` with `security_and_analysis.secret_scanning_push_protection.status` set to `enabled` |

Read settings back after changes. Committed configuration files alone do not enable these repository controls.
