# mdrun — Markdown Runner

[![CI](https://github.com/mbackschat/mdrun/actions/workflows/ci.yml/badge.svg)](https://github.com/mbackschat/mdrun/actions/workflows/ci.yml)
[![Release builds](https://github.com/mbackschat/mdrun/actions/workflows/release.yml/badge.svg)](https://github.com/mbackschat/mdrun/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024-orange.svg)](Cargo.toml)
[![GitHub release](https://img.shields.io/github/v/release/mbackschat/mdrun)](https://github.com/mbackschat/mdrun/releases)

**Demonstrate a CLI feature. Keep a living notebook.**

Your coding agent has added a command-line option. The tests pass. Before you merge, you want to see the same input with and without the option. Ask for a walkthrough you can read in the pull request and run again after the next release.

Or you’ve answered a question with a few shell commands. Next month the data will change. Keep the question, the commands, the answers and your interpretation together in a Markdown notebook. Rerun it to see which conclusions need another look.

**mdrun records real command output in ordinary Markdown.** You can also write the Markdown by hand. `mdrun verify` runs the commands again and shows where the results changed.

| Start here | What you’ll see | Tools for this example |
| --- | --- | --- |
| [Demonstrate a CLI feature](#demonstrate-a-cli-feature) | Does the production filter exclude a test beside the code it tests? | mdrun and LOCmetry |
| [Keep a living notebook](#keep-a-living-notebook) | A customer pays. How much is still due, and who needs a reminder? | mdrun, SQLite and jq |
| [Inspect a notebook](#inspect-a-notebook-with-mdrun) | Find and read a command without executing it | mdrun alone |

Simon Willison [created Showboat to help coding agents demonstrate their work](https://simonwillison.net/2026/feb/10/showboat-and-rodney/). mdrun builds on its document format and [adds searchable commands, previews and parallel verification](#what-mdrun-adds-to-showboat). Optional [JVM, Node and Python SDKs](#connect-your-cli-with-an-sdk) let a CLI [reuse its startup work](#why-i-built-mdrun) across a walkthrough.

[Install mdrun](#install-and-get-help) · [Copy an agent prompt](#ask-a-coding-agent) · [Try warm execution](#try-it-with-python) · [Browse commands](#command-reference)

## Demonstrate a CLI feature

[LOCmetry](https://github.com/mbackschat/locmetry) counts source lines by language and purpose. Imagine reviewing its `--table-purpose` option. A test file sits right beside the application code in `src/`. Does selecting `production` still leave the test out?

The [recorded walkthrough](docs/examples/locmetry.md) uses a tiny shop with one line of production code and two lines of tests. Both files are JavaScript. Here is the Markdown you could put in the pull request.

````markdown
# How much code ships?

Count all JavaScript in the shop, including tests.

```sh
locmetry shop --no-user-config --tables-only
```

```output
 ──────────────────────────────────────────────────────────────────────────────────
 Language    Files  Lines  Code │ Comments  Blanks │ Prod.  Test  Other │ Test/prod
 ───────────────────────────────┼──────────────────┼────────────────────┼──────────
 JavaScript      2      3     3 │        0       0 │     1     2      0 │      2.00
 ───────────────────────────────┼──────────────────┼────────────────────┼──────────
 Total           2      3     3 │        0       0 │     1     2      0 │      2.00
```

Now show only production code. The test lives in the same folder.

```sh
locmetry shop --no-user-config --tables-only --table-purpose production
```

```output
 ─────────────────────────────────────────────────────────────
 Language    Files  Lines  Code │ Comments  Blanks │ Comment %
 ───────────────────────────────┼──────────────────┼──────────
 JavaScript      1      1     1 │        0       0 │      0.0%
 ───────────────────────────────┼──────────────────┼──────────
 Total           1      1     1 │        0       0 │      0.0%
```
````

Read the **Code** column. The first table counts all three lines and splits them into one production line and two test lines. The second table contains just one line in one file. That’s the distinction the reviewer needed to see.

### Try the CLI walkthrough

With [mdrun](#install-and-get-help) and [LOCmetry 0.12.0](https://github.com/mbackschat/locmetry/releases/tag/v0.12.0) on your path, create the sample project in an empty directory. `package.json` identifies a JavaScript project. LOCmetry reads the files, so there’s no need to install JavaScript packages or run the test.

```sh
mkdir -p shop/src
printf '{}\n' > shop/package.json
printf 'export const total = (price, qty) => price * qty;\n' > shop/src/cart.js
printf 'import { total } from "./cart.js";\ntest("total", () => expect(total(4, 3)).toBe(12));\n' > shop/src/cart.test.js
```

`--no-user-config` ignores personal LOCmetry settings. `--tables-only` keeps dates and local paths out of the recording.

### Verify the walkthrough

Save the Markdown above as **`tour.md`** alongside `shop/`. From the same directory, run the walkthrough.

```sh
mdrun verify tour.md
```

**A match is quiet.** mdrun runs each `sh` block in a shell, compares its combined standard output and error with the following `output` block and exits with status `0` when both match.

Try changing `--table-purpose production` to `--table-purpose test` in `tour.md`. Verify again. The table still has one file, but the code count changes from one to two. mdrun exits with status `1` and leaves your Markdown untouched.

## Keep a living notebook

Ari has two unpaid invoices. Bea has paid. Cam has one invoice outstanding. You need to know **how much is due** and **who needs a reminder**. The answers belong together, and tomorrow they might change.

The [payment notebook](docs/examples/reminders.md) reads [four example invoices and a query](docs/examples/invoices.sql) from `invoices.sql`. SQLite groups unpaid invoices by customer and sends the balances to jq as JSON. The first calculation adds them up to **85**. The next command takes one address per customer and uses `-r` to print plain text.

````markdown
```sh
sqlite3 -batch -init /dev/null -json :memory: < invoices.sql |
  jq -r '.[].email'
```

```output
ari@example.org
cam@example.org
```
````

Ari appears only once. The notebook prints addresses without sending messages. Each shell block starts fresh and reads the same input file, so you can reproduce the analysis without a running database or a persistent interpreter.

### Run the notebook

Save [reminders.md](docs/examples/reminders.md) and [invoices.sql](docs/examples/invoices.sql) together in an empty directory. Use the raw files. With [mdrun](#install-and-get-help), the SQLite shell (`sqlite3` with JSON support) and `jq` on your path, run this from that directory. This example is independent of LOCmetry.

```sh
mdrun verify reminders.md
```

### Record a payment

Cam pays the outstanding 30. In your copy of `invoices.sql`, change `('cam@example.org', 30, 0)` to `('cam@example.org', 30, 1)`. The last field marks the invoice as paid. Leave the notebook alone and run `mdrun verify reminders.md` again.

```text
block 2:
  expected: 85
  actual:   55
block 5:
  expected: ari@example.org
cam@example.org
  actual:   ari@example.org
```

The total fell to **55** and Cam disappeared from the list. Both changes are correct. To review the updated results alongside the original, ask mdrun to write a separate copy.

```sh
mdrun verify reminders.md --output candidate.md
```

This still reports the differences and exits with status `1`. The last result in `candidate.md` now contains only Ari.

````markdown
```output
ari@example.org
```
````

**Read the explanation again.** The notebook still says Cam owes 30. mdrun refreshes captured output and preserves your prose. Check that Ari’s 40 and 15 account for the new total, revise the explanation and verify the candidate before adopting it. See the [update workflow](docs/guides/documents.md#check-changes-without-overwriting-evidence).

## Record a walkthrough

You can write either document by hand. To capture the commands and results automatically, run this beside the `shop/` directory from the [CLI example](#try-the-cli-walkthrough). Start with a new filename.

```sh
mdrun init recorded.md 'How much code ships?'
mdrun note recorded.md 'Count all JavaScript in the shop, including tests.'
mdrun exec recorded.md sh 'locmetry shop --no-user-config --tables-only'
mdrun note recorded.md 'Now show only production code. The test lives in the same folder.'
mdrun exec recorded.md sh 'locmetry shop --no-user-config --tables-only --table-purpose production'
mdrun verify recorded.md
```

`init` creates the document. `note` writes the explanation. `exec` runs the command, prints what it captured and appends the command and result as a pair. Open `recorded.md` to see the [finished walkthrough](docs/examples/locmetry.md).

<details>
<summary>See how the generated Markdown starts</summary>

````markdown
# How much code ships?

*2026-12-13T11:19:17Z by mdrun 0.1.0*
<!-- mdrun-id: 4ce7c8d8-500c-4c01-8d27-3e6828a9e12d -->

Count all JavaScript in the shop, including tests.

```sh
locmetry shop --no-user-config --tables-only
```

```output
 ──────────────────────────────────────────────────────────────────────────────────
 Language    Files  Lines  Code │ Comments  Blanks │ Prod.  Test  Other │ Test/prod
 ───────────────────────────────┼──────────────────┼────────────────────┼──────────
 JavaScript      2      3     3 │        0       0 │     1     2      0 │      2.00
 ───────────────────────────────┼──────────────────┼────────────────────┼──────────
 Total           2      3     3 │        0       0 │     1     2      0 │      2.00
```
````

Your timestamp and document ID will differ. The commands and their results are the same as in the handwritten file.

</details>

## Inspect a notebook with mdrun

A colleague sends you [reminders.md](docs/examples/reminders.md). You want to find the filter that selects addresses before running anything. Save the notebook and try this with just mdrun installed.

```sh
mdrun list reminders.md --filter=.email
```

```text
reminders.md:29	block 5	Who should hear from us?	sh	sqlite3 -batch -init /dev/null -json :memory: < invoices.sql |
```

Where is `.email`? The inventory shows the first line of the command, but `--filter` searches its entire text, as well as filenames and headings. Preview the matching block to see the rest.

```sh
mdrun preview reminders.md 5
```

````markdown
```sh
sqlite3 -batch -init /dev/null -json :memory: < invoices.sql |
  jq -r '.[].email'
```
````

The filter is on the second line. Use the block number from your inventory because edits can move it. Block numbers count parsed blocks from zero, including prose and output. Omit `--filter` to list every command or add `--json` for scripts.

**Neither command executes the document.** Inspect unfamiliar commands before verification. Replay can change files and does not undo those changes. It skips image blocks and runs commands without a recorded output block without checking their result. If an [exit status](docs/guides/reference.md#exit-status) matters, print it as part of the command. A matching error message can pass verification.

## Ask a coding agent

**For a pull request**, give the agent this prompt in a project with mdrun installed.

> Read `mdrun --help`. Create `walkthrough.md` to demonstrate the CLI feature you just implemented. Show the default behavior, then run the same input with the new option. Include one edge case a reviewer might miss. Explain each result. Use small, repeatable inputs, list prerequisites and avoid private data or destructive operations. Capture real output with `mdrun exec`. Check it against the requirements, then run `mdrun verify walkthrough.md` and report the outcome.

**For a living notebook**, give the agent a question and a repeatable data source.

> Use mdrun to create a Markdown notebook answering this question. Identify the inputs and explain how to reproduce the analysis. Record the queries and actual results, check the conclusion against the data and explain what would change your answer. Keep private data out of the notebook. Verify it and tell me how to refresh it when new data arrives.

**For a getting-started guide**, ask for a complete task.

> Use mdrun to teach a first-time user how to accomplish one useful task with this CLI. Carry the same example through the commands. Introduce each option when the reader needs it. If you change something, read it back to show the effect. Record actual output and verify the finished guide from a clean starting point.

**For a bug fix**, keep the example that exposed the bug.

> Use mdrun to demonstrate the fixed behavior on the smallest input that used to fail. Include a nearby case that already worked. Explain the difference, capture both results and verify the document. State which behavior you checked independently of replay.

## Replay an existing Showboat guide

[LOCmetry](https://github.com/mbackschat/locmetry) measures source code by language and purpose. Its [comparison walkthrough](https://github.com/mbackschat/locmetry/blob/v0.12.0/docs/cli/compare.md) asks a concrete question. If you add one line of TypeScript, where does the increase show up?

The guide saves a baseline, appends a line to a temporary copy of a sample project and measures it again. `locmetry compare` shows source code rising from **29 to 30 lines** and production code from **20 to 21**. Later, `--member web` narrows the comparison to one part of a workspace.

The original guide was recorded with **Showboat 0.6.1**. You can inspect and replay all seven executable blocks with mdrun, preserving the original Markdown and authoring metadata.

<details>
<summary>Try the LOCmetry case study</summary>

Download and unpack the [LOCmetry 0.12.0 source archive](https://github.com/mbackschat/locmetry/archive/refs/tags/v0.12.0.zip). From the unpacked project root, use [LOCmetry 0.12.0](https://github.com/mbackschat/locmetry/releases/tag/v0.12.0) on your `PATH`, mdrun, Bash, jq and Python 3.

```sh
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

For the notebook, Python and Gradle examples, [download and unpack the source](https://github.com/mbackschat/mdrun/archive/refs/heads/main.zip). To build your own executable, run this from the unpacked project root with Rust 1.98.1.

```sh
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

The standard tests inspect both examples offline. To replay them with LOCmetry 0.12.0, SQLite and jq on your path, run `cargo test --locked --test integration bootstrap::readme_ -- --include-ignored`.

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
