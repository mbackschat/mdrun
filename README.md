# mdrun — Markdown Runner

[![CI](https://github.com/mbackschat/mdrun/actions/workflows/ci.yml/badge.svg)](https://github.com/mbackschat/mdrun/actions/workflows/ci.yml)
[![Release builds](https://github.com/mbackschat/mdrun/actions/workflows/release.yml/badge.svg)](https://github.com/mbackschat/mdrun/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024-orange.svg)](Cargo.toml)
[![GitHub release](https://img.shields.io/github/v/release/mbackschat/mdrun)](https://github.com/mbackschat/mdrun/releases)

**Show what your CLI does. Keep the examples working.**

Your coding agent just added a command-line option. The tests pass. Before you merge, you want to see what users will type, what changes with the option enabled and what happens if they get it wrong.

Ask for a Markdown walkthrough in the pull request. **mdrun captures commands and their actual output together.** Read the result on GitHub, commit it alongside the code and run `mdrun verify` after the next change to see where the documentation has fallen behind.

Simon Willison [created Showboat to help coding agents demonstrate their work](https://simonwillison.net/2026/feb/10/showboat-and-rodney/). mdrun builds on that format. It can [inspect existing Showboat documents without running them](#two-cli-case-studies), check independent walkthroughs in parallel and [reuse application startup in warm sessions](#why-i-built-mdrun) with optional [JVM, Node and Python SDKs](#connect-your-cli-with-an-sdk).

[Install mdrun](#install-and-get-help) · [Try the Git walkthrough](#what-would-git-remove) · [Copy an agent prompt](#ask-a-coding-agent) · [Try warm execution](#try-it-with-python) · [Browse commands](#command-reference)

## What would Git remove?

You want to clear a build directory without losing your notes or local configuration. Git ignores `build/` and `.env`. Your `notes.txt` is untracked. Which files would `git clean` remove?

Read the [rendered walkthrough](docs/examples/cleanup.md) or copy the Markdown below. Every command uses `-C sample` to work in the example repository and `-n` for a dry run. The `-d` option includes untracked directories.

````markdown
# What would Git remove?

Preview a cleanup, including untracked directories.

```sh
git -C sample clean -n -d
```

```output
Would remove notes.txt
```

Only ignored files this time. Watch out for the local configuration.

```sh
git -C sample clean -n -d -X
```

```output
Would remove .env
Would remove build/
```

Limit the preview to the build directory.

```sh
git -C sample clean -n -d -X -- build/
```

```output
Would remove build/
```
````

The first command would remove your notes and leave the build untouched. Uppercase `-X` selects only ignored files, including your local configuration. Only the last command limits the preview to `build/`.

### Try it in an empty directory

With Git and [mdrun](#install-and-get-help) installed, run these commands in a new, empty directory. They create the `sample` repository and three empty files. Staging `.gitignore` keeps it out of the cleanup preview. The locale makes Git print the English messages shown above.

```sh
export LC_ALL=C
git init -q sample
printf 'build/\n.env\n' > sample/.gitignore
git -C sample add .gitignore
mkdir sample/build
touch sample/build/report.txt sample/notes.txt sample/.env
```

### Verify the walkthrough

Save the Markdown above as **`cleanup.md`** beside `sample/`. From that same directory, run the walkthrough.

```sh
mdrun verify cleanup.md
```

**A match is quiet.** mdrun runs each `sh` block in a shell, compares its combined standard output and error with the following `output` block and exits with status `0` when all three match.

### Change one letter

In the second command only, change `-X` to `-x`. Keep `-n` and the recorded output in place. Run `mdrun verify cleanup.md` again.

```text
block 5:
  expected: Would remove .env
Would remove build/
  actual:   Would remove .env
Would remove build/
Would remove notes.txt
```

Lowercase `-x` includes both ignored and ordinary untracked files. Your notes are back on the list. The command still succeeds, but the walkthrough now gives the wrong advice. mdrun identifies the changed command as `block 5`, exits with status `1` and leaves the document untouched.

<details>
<summary>What if the change was intentional?</summary>

While the second command still uses `-x`, write a candidate with fresh output.

```sh
mdrun verify cleanup.md --output candidate.md
```

The verification still reports the difference and exits with status `1`. The second result in `candidate.md` now reads like this.

````markdown
```output
Would remove .env
Would remove build/
Would remove notes.txt
```
````

Review the prose too. “Only ignored files” no longer describes this command. See the [update workflow](docs/guides/documents.md#check-changes-without-overwriting-evidence) before replacing the original.

</details>

Restore uppercase `-X` in `cleanup.md` for the rest of the tour.

## Record a walkthrough

You can write the Markdown directly, as above. To avoid copying terminal output by hand, have mdrun [record the same walkthrough](docs/examples/cleanup.md). Run this beside `sample/` with a new filename.

```sh
mdrun init recorded.md 'What would Git remove?'
mdrun note recorded.md 'Preview a cleanup, including untracked directories.'
mdrun exec recorded.md sh 'git -C sample clean -n -d'
mdrun note recorded.md 'Only ignored files this time. Watch out for the local configuration.'
mdrun exec recorded.md sh 'git -C sample clean -n -d -X'
mdrun note recorded.md 'Limit the preview to the build directory.'
mdrun exec recorded.md sh 'git -C sample clean -n -d -X -- build/'
mdrun verify recorded.md
```

`init` creates the document. `note` writes the explanation. `exec` runs the command, prints what it captured and appends the command and result as a pair. Open `recorded.md` in a Markdown preview to see what your reviewer will read.

<details>
<summary>See how the generated Markdown starts</summary>

````markdown
# What would Git remove?

*2026-12-13T11:05:12Z by mdrun 0.1.0*
<!-- mdrun-id: ed763d35-2156-47c4-9ca1-0abfb71df442 -->

Preview a cleanup, including untracked directories.

```sh
git -C sample clean -n -d
```

```output
Would remove notes.txt
```
````

Your timestamp and document ID will differ. The commands and their results are the same as in the handwritten file.

</details>

## Ask a coding agent

**For a pull request**, give the agent this prompt in a project with mdrun installed.

> Read `mdrun --help`. Create `walkthrough.md` to demonstrate the CLI feature you just implemented. Show the default behavior, then run the same input with the new option. Include one edge case a reviewer might miss. Explain each result. Use small, repeatable inputs, list prerequisites and avoid private data or destructive operations. Capture real output with `mdrun exec`. Check it against the requirements, then run `mdrun verify walkthrough.md` and report the outcome.

**For a getting-started guide**, ask for a complete task.

> Use mdrun to teach a first-time user how to accomplish one useful task with this CLI. Carry the same example through the commands. Introduce each option when the reader needs it. If you change something, read it back to show the effect. Record actual output and verify the finished guide from a clean starting point.

**For a bug fix**, keep the example that exposed the bug.

> Use mdrun to demonstrate the fixed behavior on the smallest input that used to fail. Include a nearby case that already worked. Explain the difference, capture both results and verify the document. State which behavior you checked independently of replay.

## Two CLI case studies

### mdrun — review a walkthrough before running it

A contributor sends you `cleanup.md`. You want to find the command that names `build/` before you run anything. Try this on the handwritten file.

```sh
mdrun list cleanup.md --filter=build/
```

```text
cleanup.md:26	block 8	What would Git remove?	sh	git -C sample clean -n -d -X -- build/
```

The match is block `8`, starting on line `26`. The block number counts parsed document blocks from zero, including prose and output. Use the number returned for your file, since edits can move it.

```sh
mdrun preview cleanup.md 8
```

````markdown
```sh
git -C sample clean -n -d -X -- build/
```
````

You can see both the dry run and the path restriction. Omit `--filter` to list all three commands. Add `--json` for scripts. The filter also searches headings, filenames and the full text of multiline commands. `preview` shows the whole block even when the inventory displays only its first line.

**Neither command executes the document.** Inspect all unfamiliar commands before verification. Replay can change files and does not undo those changes. It compares recorded output, skips image blocks and runs commands that lack an output block without checking their result. If an exit status matters, [print it as part of the command](docs/guides/reference.md#exit-status). A matching error message can pass verification.

### LOCmetry — replay a Showboat guide unchanged

[LOCmetry](https://github.com/mbackschat/locmetry) measures source code by language and purpose. Its [comparison walkthrough](https://github.com/mbackschat/locmetry/blob/v0.12.0/docs/cli/compare.md) asks a concrete question. If you add one line of TypeScript, where does the increase show up?

The guide saves a baseline, appends a line to a temporary copy of a sample project and measures it again. `locmetry compare` shows source code rising from **29 to 30 lines** and production code from **20 to 21**. Later, `--member web` narrows the comparison to one part of a workspace.

The original guide was recorded with **Showboat 0.6.1**. You can inspect and replay all seven executable blocks with mdrun, preserving the original Markdown and authoring metadata.

<details>
<summary>Try the LOCmetry case study</summary>

Use [LOCmetry 0.12.0](https://github.com/mbackschat/locmetry/releases/tag/v0.12.0) on your `PATH`, mdrun, Git, Bash, jq and Python 3. Start in a directory where `locmetry` does not exist.

```sh
git clone --depth 1 --branch v0.12.0 https://github.com/mbackschat/locmetry.git
cd locmetry
mdrun list docs/cli/compare.md --filter=--member
mdrun preview docs/cli/compare.md 14
```

The filter finds the option inside a multiline command. Block `14` first loads [LOCmetry's setup script](https://github.com/mbackschat/locmetry/blob/v0.12.0/scripts/cli-demo-env.sh), which gives each example a fresh temporary workspace. Review the [full guide](https://github.com/mbackschat/locmetry/blob/v0.12.0/docs/cli/compare.md) and the script, then point it at your installed executable.

```sh
export LOCMETRY_BIN="$(command -v locmetry)"
mdrun verify docs/cli/compare.md
```

A successful run exits quietly. The guide supplies its own sample data. You don't need a Rust build or a Showboat installation.

</details>

## What mdrun adds to Showboat

Keep your existing Showboat documents. The seven [document commands](docs/plans/compatibility.md) follow the Showboat 0.6.1 workflow, including `verify`, `extract` and remote delivery through `SHOWBOAT_REMOTE_URL`. Newly recorded documents identify mdrun. Its command-line parser, help and diagnostics differ from Showboat's.

| When you want to… | What mdrun adds |
| --- | --- |
| Review a folder of walkthroughs before executing them | [Searchable command inventory and full source previews](docs/guides/documents.md#find-inspect-and-recreate), including JSON inventory for agents |
| Find instructions without leaving the terminal | [Offline guides](docs/guides/README.md) and installed manuals |
| Avoid paying for application startup on every call | [Managed sessions](docs/guides/sessions.md) with an adapter supplied by your application |
| Check several independent guides together | [`verify-many`](docs/guides/sessions.md#independent-documents) runs documents in parallel with a shared binding, preserves result order and gives each warm document its own worker |
| Confirm which calls actually reused a worker | [Machine-readable reports](docs/guides/sessions.md) with routing decisions, worker starts and timing |

mdrun is an independent project with no affiliation with or endorsement from Showboat.

## More ways to use executable Markdown

### Show a reviewer what changed on screen

In [Simon Willison’s form demo](https://github.com/simonw/showboat-demos/blob/main/rodney/README.md#form-interaction), you can see the empty form, the completed fields and the result after submission. His browser tool, Rodney, takes the screenshots. A separate command reads the confirmation text from the page.

Use the same pattern with your browser tool of choice. [Attach the screenshots with `mdrun image`](docs/guides/documents.md#correct-an-entry-or-add-an-image) and record the command that reads the confirmation with `mdrun exec`. A reviewer can spot a clipped message in the picture. **`mdrun verify` checks the recorded text and skips image blocks.** It does not retake or compare screenshots.

### Explore data and code

| Task | What to capture |
| --- | --- |
| [Prepare a payment reminder list](docs/examples/reminders.md) | Check invoice totals, then turn the same query into one address per customer. This optional SQLite and jq walkthrough runs offline. |
| [Test an API](https://simonwillison.net/guides/agentic-engineering-patterns/agentic-manual-testing/) | Send a request to a local test service, read the resource back and show how an invalid request fails. Select stable fields for replay. |
| [Explain a codebase](https://simonwillison.net/guides/agentic-engineering-patterns/linear-walkthroughs/) | Extract short passages from the source alongside your explanation. Verification can flag a passage that changed. |
| [Share a data investigation](https://simonwillison.net/2026/feb/17/chartroom-and-datasette-showboat/) | Record the query and its numbers, then attach a chart so readers can see the trend. |

## Why I built mdrun

I wanted to document a JVM command-line tool. A single walkthrough could call the program dozens of times. Each call started a JVM, loaded the same classes and initialized the same application. I wanted to pay that cost once and still be able to check the very same Markdown against the packaged CLI.

With ordinary `mdrun verify`, each invocation starts afresh. With a **warm session**, eligible calls share one running application worker. Every command still runs and reads current input. The application developer provides an adapter that decides which calls are safe to reuse and cleans up between them.

### Try it with Python

From the root of an [mdrun checkout](#install-and-get-help), with Python 3.12+ and mdrun installed or built locally, run the [Python demo](docs/examples/warm-python.md). No extra Python packages are needed.

```sh
python3 examples/warm-python/run.py
```

The demo supplies [a small word counter](examples/warm-python/application.py). With [ordinary verification](docs/examples/warm-python.md#start-with-mdrun-without-worker-reuse), counting two inputs starts Python twice. The demo uses a temporary command named `wordcount` so mdrun can verify **the same documents** with fresh processes and again with warm workers. Here is the relevant part of the generated `first.md`.

````markdown
```sh
echo "red green blue" | wordcount
```

```output
lines=1 words=3
```

```sh
echo "red green blue gold silver" | wordcount
```

```output
lines=1 words=5
```
````

The runner records a third call in `second.md`. These lines from its checks show how the three calls ran during recording, fresh-process replay and parallel verification, respectively.

```text
Verified literal output: warm=3 cold=0 workers=1 cleanup=clean
Verified literal output: warm=0 cold=3 workers=0 cleanup=clean
Verified literal output: warm=3 cold=0 workers=2 cleanup=clean
```

One worker records both documents. Cold replay starts Python three times. Parallel verification gives each document its own worker, so the two calls in `first.md` share one. The counts match in all three runs.

The runner deliberately checks whether a cold run could pass as warm. Expect that check to fail, followed by the batch check and a final `Demo passed` message with paths to the files.

<details>
<summary>Where does wordcount come from, and how is the Markdown recorded?</summary>

The demo's [setup script](examples/warm-python/prepare.py) writes `binding.json`. This file names the command and tells mdrun how to start the ordinary application and its [Python adapter](examples/warm-python/worker.py). For the duration of a session, mdrun adds a temporary directory to the front of the session's `PATH`. The command is a symbolic link.

```text
<session-directory>/bin/wordcount → /path/to/mdrun
```

The link starts a short-lived mdrun client. In cold mode the request starts a new Python process. In warm mode the adapter calls `count_stdin` in the running worker with fresh streams. Your terminal's `PATH` stays unchanged.

The runner starts a managed session around [author.sh](examples/warm-python/author.sh). The script receives the mdrun executable path as `$mdrun` and records the blocks shown above.

```sh
"$mdrun" init first.md 'Fresh inputs in one Python worker'
"$mdrun" exec first.md sh 'echo "red green blue" | wordcount'
"$mdrun" exec first.md sh 'echo "red green blue gold silver" | wordcount'
```

The [complete walkthrough](docs/examples/warm-python.md#run-the-demo) shows how to inspect the generated files and run each check separately.

</details>

### When does reuse pay off?

In a [synthetic benchmark](docs/performance.md#current-host-comparison), mdrun verified twenty commands with changing inputs. These are median times for complete sessions over five alternating pairs on macOS arm64, measured on 2026-11-16. They include startup, execution, shutdown and reporting. Application preparation was separate.

| Runtime | Fresh processes | One warm worker | Speedup |
| --- | ---: | ---: | ---: |
| JVM | 1,979 ms | 401 ms | 4.9× |
| Node | 1,852 ms | 358 ms | 5.2× |
| Python | 1,568 ms | 382 ms | 4.1× |

The benchmark uses a different workload from the word counter. Measure your own walkthrough before investing in an adapter. Reuse helps most when initialization accounts for much of the elapsed time.

## Connect your CLI with an SDK

Keep your ordinary command-line entry point. Use a worker SDK to call the same application logic repeatedly. The SDK handles communication and request streams. You write the adapter, decide what can stay initialized and ensure each call finishes without leaking work or state into the next.

| Runtime | What you integrate | Start here |
| --- | --- | --- |
| JVM | A Java 21 adapter around a callable command, with the SDK and Jackson jars | [JVM SDK](sdk/jvm/README.md) · [Gradle packaging](examples/gradle-jvm/README.md) · [Output and diagnostics](sdk/jvm/examples/README.md) |
| Node | An adapter importing the dependency-free `index.mjs` worker module | [Node SDK](sdk/node/README.md) |
| Python | An application factory and adapter using `mdrun_sdk` on Python 3.12+ | [Python SDK](sdk/python/README.md) · [Wheel installation with uv](docs/sdk-distribution.md#install-the-python-sdk-with-uv) |

[Pin the host and SDK downloads](docs/sdk-distribution.md) to the same release. Supply a `binding.json` naming the command, worker and ordinary launcher. Once your own `demo.md` calls that command, compare both routes.

```sh
mdrun verify demo.md --binding binding.json --mode cold --report cold.json
mdrun verify demo.md --binding binding.json --require-warm --report warm.json
```

`--mode cold` exercises the packaged launcher. `--require-warm` rejects a forwarded call that would need a fresh process. Compare application statuses and file effects as well as output. The [reports](docs/guides/sessions.md#verify-and-inspect-the-route) show how many workers started, which calls reused them and whether cleanup succeeded. Check the [ownership limits](docs/guides/sessions.md#context-and-ownership-limits) before enabling reuse.

## Install and get help

On supported macOS and Linux systems, install with Homebrew.

```sh
brew install mbackschat/tap/mdrun
```

Or [download mdrun 0.1.0](https://github.com/mbackschat/mdrun/releases/tag/v0.1.0) for macOS Apple Silicon or Linux x86_64/arm64. Check `SHA256SUMS`, then put the extracted `mdrun` binary on your `PATH` or install the Linux `.deb` or `.rpm` package. See [distribution](docs/distribution.md) for platform details.

The standalone executable starts without Rust, Go, Java, Node, Python or Showboat. Your example commands still need their own tools and interpreters.

For the Python and Gradle demos, clone the repository. To build your own executable, use Rust 1.98.1 and run the final command.

```sh
git clone https://github.com/mbackschat/mdrun.git
cd mdrun
cargo build --release --locked
```

The build produces `target/release/mdrun`. Put that executable on your `PATH` to use it from any directory.

| Task | Command |
| --- | --- |
| Find a command or see a runnable example | `mdrun -h` or `mdrun --help` |
| Look up a command's options | `mdrun verify --help` |
| Read an offline guide | `mdrun guide documents`, `mdrun guide sessions` or `mdrun guide reference` |
| Read the installed manuals | `man mdrun` or `man mdrun-verify` with packaged installs |

**[Unreleased](CHANGELOG.md#unreleased)** features require a current source build.

| Task | Command or option |
| --- | --- |
| Browse guide sections | `mdrun guide sessions --sections` |
| Read one section | `mdrun guide sessions --section cold-route-reasons` |
| Show the matching line in a multiline command | `mdrun list docs/cli/compare.md --filter=--member --match-excerpt --json` in the LOCmetry checkout |
| Diagnose a slow call | Add [`--trace calls.jsonl`](docs/guides/sessions.md#reading-an-invocation-trace) to a managed run with a new filename |

## Command reference

| Task | Command | Effect |
| --- | --- | --- |
| Start a demonstration | `init FILE TITLE` | Create a document and refuse an existing file |
| Explain a step | `note FILE [TEXT]` | Append Markdown |
| Run and capture | `exec FILE LANG [CODE]` | Append code and combined output |
| Include an image | `image FILE [INPUT]` | Copy an image beside the document and append its reference |
| Undo the last entry | `pop FILE` | Remove the final note or code/output pair |
| Check the recording | `verify FILE` | Replay and compare recorded output |
| Recreate the authoring commands | `extract FILE` | Print a shell script to inspect before running |
| Discover commands | `list FILE...` | Show an inventory, optionally filtered or JSON |
| Inspect one command | `preview FILE BLOCK` | Print complete fenced source without execution |
| Reuse an application | `session --binding FILE -- COMMAND...` | Run an author script with a prepared cooperative binding |
| Verify independent documents | `verify-many --binding FILE FILE...` | Run bounded sessions for independent documents |
| Read offline | `guide [TOPIC]` | Show task guides and reference notes |

Global `--workdir DIR` changes where code executes. Document, image and output paths still resolve from your calling directory. Use `--` before positional values starting with a hyphen.

## Contribute and follow progress

The README tests use Git to create a temporary repository and check all three dry runs. They need no network access or LOCmetry installation.

```sh
cargo test --locked
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
```

[CI on macOS and Linux](.github/workflows/ci.yml) runs independent tests and compares document behavior with Showboat 0.6.1. Runtime and SDK checks use separately prepared fixtures. The [dependency policy](docs/security.md) requires a 14-day wait for new releases and documents exceptions for verified security fixes.

| Read | Purpose |
| --- | --- |
| [Contributor instructions](CLAUDE.md) | Coding-agent conventions, also available via the `AGENTS.md` symlink |
| [Documentation index](docs/README.md) | Guides, contracts, SDKs and release instructions |
| [Product contract](docs/PRODUCT.md) | Supported behavior and accepted goals |
| [Implementation plan](docs/PLAN.md) | Outstanding work and qualification evidence |
| [Compatibility](docs/plans/compatibility.md) | Pinned Showboat behavior and intentional differences |
| [Changelog](CHANGELOG.md) | User-visible changes |

LOCmetry inspired the project layout, command help and distribution conventions. mdrun uses the [MIT License](LICENSE) and includes [third-party crate notices](THIRD_PARTY_NOTICES.txt) in its distributions.
