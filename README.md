# mdrun — Markdown Runner

[![CI](https://github.com/mbackschat/mdrun/actions/workflows/ci.yml/badge.svg)](https://github.com/mbackschat/mdrun/actions/workflows/ci.yml)
[![Release builds](https://github.com/mbackschat/mdrun/actions/workflows/release.yml/badge.svg)](https://github.com/mbackschat/mdrun/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024-orange.svg)](Cargo.toml)
[![GitHub release](https://img.shields.io/github/v/release/mbackschat/mdrun)](https://github.com/mbackschat/mdrun/releases)

**Show what you built. Document how it works. Keep a living notebook.**

Your coding agent has added a command-line option. The tests pass. Before you merge, you want to see the same input with and without the option. Ask for a walkthrough you can read in the pull request and run again after the next release.

Or you’ve answered a question with a few shell commands. Next month the data will change. Keep the question, the commands, the answers and your interpretation together in a Markdown notebook. Rerun it to see which conclusions need another look.

**mdrun records real command output in ordinary Markdown.** You can also write the Markdown by hand. Send the document and its inputs to a reviewer. They can read your explanation, inspect the commands and run `mdrun verify` to see whether they get the same results.

To try an example, run the individual document named in its instructions. This README includes setup commands and sample output for several independent tasks. Running the whole page would also try to execute those snippets.

| Start here | What you’ll see | Tools for this example |
| --- | --- | --- |
| [Demonstrate a CLI feature](#demonstrate-a-cli-feature) | Does the production filter exclude a test beside the code it tests? | mdrun and LOCmetry |
| [Keep a living notebook](#keep-a-living-notebook) | A customer pays. How much is still due, and who needs a reminder? | mdrun, SQLite and jq |
| [Keep a README up to date](#keep-a-readme-up-to-date) | Does the page still show the reviewed example? | mdrun development build |
| [Inspect a notebook](#inspect-a-notebook-with-mdrun) | Find and read a command without executing it | mdrun alone |
| [Already using Showboat?](#already-using-showboat) | Replay an existing guide and see what mdrun adds | mdrun and the tools your guide calls |

Simon Willison [created Showboat to help coding agents demonstrate their work](https://simonwillison.net/2026/feb/10/showboat-and-rodney/). mdrun builds on its document format and [adds searchable commands, previews and parallel verification](#what-mdrun-adds-to-showboat). Optional [JVM, Node and Python SDKs](#connect-your-cli-with-an-sdk) let a CLI [reuse its startup work](#why-i-built-mdrun) across a walkthrough.

[Install mdrun](#install-and-get-help) · [Copy an agent prompt](#ask-a-coding-agent) · [More use cases](#more-use-cases) · [Try warm execution](#try-it-with-python) · [Example gallery](docs/examples/README.md) · [Documentation](docs/README.md)

## Use cases

### Demonstrate a CLI feature

[LOCmetry](https://github.com/mbackschat/locmetry) counts source lines by language and purpose. Imagine reviewing its `--table-purpose` option. A test file sits right beside the application code in `src/`. Does selecting `production` still leave the test out?

The [recorded walkthrough](docs/examples/locmetry.md) uses a tiny shop with one line of production code and two lines of tests. Both files are JavaScript. Here is the Markdown you could put in the pull request.

<!-- mdrun:include docs/examples/locmetry.md source checksum=bed35b29deec2cd3 -->

````markdown
# How much code ships?

Use LOCmetry 0.12.0 and run mdrun from the directory containing `shop/`. Put `{}` in `shop/package.json`, one line of JavaScript in `shop/src/cart.js` and two lines of test code in `shop/src/cart.test.js`. LOCmetry reads the files without executing them.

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

<!-- /mdrun:include -->

Read the **Code** column. The first table counts all three lines and splits them into one production line and two test lines. The second table contains just one line in one file. That’s the distinction the reviewer needed to see.

#### Try the CLI walkthrough

With [mdrun](#install-and-get-help) and [LOCmetry 0.12.0](https://github.com/mbackschat/locmetry/releases/tag/v0.12.0) on your path, create the sample project in an empty directory. `package.json` identifies a JavaScript project. LOCmetry reads the files, so there’s no need to install JavaScript packages or run the test.

```sh
mkdir -p shop/src
printf '{}\n' > shop/package.json
printf 'export const total = (price, qty) => price * qty;\n' > shop/src/cart.js
printf 'import { total } from "./cart.js";\ntest("total", () => expect(total(4, 3)).toBe(12));\n' > shop/src/cart.test.js
```

`--no-user-config` ignores personal LOCmetry settings. `--tables-only` keeps dates and local paths out of the recording.

#### Verify the walkthrough

Save [the raw recording](docs/examples/locmetry.md?raw=true) as **`locmetry.md`** beside `shop/`, or copy the Markdown above into that file.

**Verification runs the commands in the document.** Before running an unfamiliar walkthrough, [inspect it with `mdrun list` and `mdrun preview`](docs/guides/verification.md#inspect-before-running). The LOCmetry commands in this walkthrough only read the sample files. Run the walkthrough from the directory containing `locmetry.md`.

```sh
mdrun verify locmetry.md
```

**A match is quiet.** mdrun runs each `sh` block in a shell, compares its combined standard output and error with the following `output` block and exits with status `0` when both match.

Change only `--table-purpose production` to `--table-purpose test` in `locmetry.md`. Run `mdrun verify locmetry.md` again. The file count stays at **one**, but the code count changes from **one to two**. mdrun reports the difference, exits with status `1` and leaves the document untouched.

<details>
<summary>See the actual mismatch for the filtered command</summary>

```text
block 5:
  expected:  ─────────────────────────────────────────────────────────────
 Language    Files  Lines  Code │ Comments  Blanks │ Comment %
 ───────────────────────────────┼──────────────────┼──────────
 JavaScript      1      1     1 │        0       0 │      0.0%
 ───────────────────────────────┼──────────────────┼──────────
 Total           1      1     1 │        0       0 │      0.0%
  actual:    ─────────────────────────────────────────────────────────────
 Language    Files  Lines  Code │ Comments  Blanks │ Comment %
 ───────────────────────────────┼──────────────────┼──────────
 JavaScript      1      2     2 │        0       0 │      0.0%
 ───────────────────────────────┼──────────────────┼──────────
 Total           1      2     2 │        0       0 │      0.0%
```

</details>

Restore `production` and verify again. The two files have different lengths precisely so a reviewer can tell which file the option selected.

### Keep a living notebook

Alice has two unpaid invoices. Bob has paid. Martin has one invoice outstanding. You need to know **how much is due** and **who needs a reminder**. The answers belong together, and tomorrow they might change.

In the [payment notebook](docs/examples/reminders.md), SQLite reads [four invoices and a query](docs/examples/invoices.sql), groups unpaid invoices by customer and sends the balances to jq as JSON. Here are the two sections of the notebook as Markdown.

<!-- mdrun:include docs/examples/reminders.md#how-much-is-outstanding source checksum=6b48ab265f4d5327 -->

````markdown
## How much is outstanding?

The query calls each balance `due`. Use jq to add the balances.

```sh
sqlite3 -batch -init /dev/null -json :memory: < invoices.sql |
  jq 'map(.due) | add'
```

```output
85
```

Alice owes 40 + 15 and Martin owes 30. Bob has paid, so the total is 85.
````

<!-- /mdrun:include -->

<!-- mdrun:include docs/examples/reminders.md#who-should-hear-from-us source checksum=606d7d1d5da36a6b -->

````markdown
## Who should hear from us?

Read each email address. The `-r` option prints it without JSON quotes.

```sh
sqlite3 -batch -init /dev/null -json :memory: < invoices.sql |
  jq -r '.[].email'
```

```output
alice@example.org
martin@example.org
```

Alice appears once even though she has two unpaid invoices.
````

<!-- /mdrun:include -->

The notebook prints addresses without sending messages. Each shell block starts fresh and reads the same input file.

#### Run the notebook

You need only two files. Save the raw [reminders.md](docs/examples/reminders.md?raw=true) and [invoices.sql](docs/examples/invoices.sql?raw=true) together in an empty directory. Install [mdrun](#install-and-get-help), the SQLite shell (`sqlite3` with JSON support) and `jq`.

[Inspect the notebook](#inspect-a-notebook-with-mdrun) and read the SQL before running it. Both commands use an in-memory database. From the directory containing the two files, run the notebook.

```sh
mdrun verify reminders.md
```

#### Record a payment

Martin pays the outstanding 30. In your copy of `invoices.sql`, change `('martin@example.org', 30, 0)` to `('martin@example.org', 30, 1)`. The last field marks the invoice as paid. Leave the notebook alone and run `mdrun verify reminders.md` again.

```text
block 2:
  expected: 85
  actual:   55
block 5:
  expected: alice@example.org
martin@example.org
  actual:   alice@example.org
```

The total fell to **55** and Martin disappeared from the list. Both changes are correct. To review the updated results alongside the original, ask mdrun to write a separate copy.

```sh
mdrun verify reminders.md --output candidate.md
```

This still reports the differences and exits with status `1`. The last result in `candidate.md` now contains only Alice.

````markdown
```output
alice@example.org
```
````

#### Review the evidence

Before editing the candidate, run it against the updated invoices.

```sh
mdrun verify candidate.md
```

**Verification passes, but the explanation still says Martin owes 30.** mdrun refreshed the captured output and preserved the prose. Check the [input rows](docs/examples/invoices.sql) in your copy. Only Alice’s 40 and 15 remain unpaid, so 55 and a single address are correct. Update the explanation before [adopting the new notebook](docs/guides/documents.md#check-changes-without-overwriting-evidence).

The same difference in output can call for two very different decisions.

| Question | Executable documentation | Living notebook |
| --- | --- | --- |
| What changed? | A CLI, an option or its documented behavior | The input data or your understanding of it |
| What should stay stable? | The behavior promised to users | The method used to answer the question |
| What might a mismatch mean? | A regression or an outdated example | A new finding or an unexpected change in the data |
| What do you do next? | Check the requirement before fixing the code or updating the guide. | Check the inputs, explain the new result and revise the conclusion. |

For either kind of review, share the exact inputs, tool versions and starting directory. A matching replay establishes that the recorded output was reproduced. Reviewers still need to check correctness, file effects and the origin of the evidence.

Want to ask a follow-up question? [Find customers who owe at least 50](docs/guides/living-notebooks.md), then [investigate how a report can lose a customer while keeping the right total](docs/examples/investigation.md).

### Keep a README up to date

The [LOCmetry walkthrough](docs/examples/locmetry.md) belongs in a pull request and on this page. Copy it by hand and the next edit leaves two versions to maintain. Even if the walkthrough passes `mdrun verify`, the README could still show an obsolete option.

**`sync` requires a [development build](#install-and-get-help).** The published 0.1.0 binary lacks this command. Put one line where the example belongs in your README. The path starts at the page’s directory.

```markdown
<!-- mdrun:include docs/examples/locmetry.md source -->
```

```sh
mdrun sync README.md
```

The result is the [walkthrough shown above](#demonstrate-a-cli-feature), including both tables. The word `source` displays the Markdown in a code block readers can copy. In the local file, mdrun adds a checksum to the opening comment and a closing comment after the excerpt. This page also includes each notebook answer from its own section.

**Two checks catch different mistakes.** Suppose a newer LOCmetry drops `--tables-only`. Replaying the walkthrough with that release reveals the broken command. Replay with the original 0.12.0 can still pass, and the README still matches the recording.

Once you fix and verify the recording, `mdrun sync README.md --check` shows where the README still has the old example. Review the diff, run `mdrun sync README.md` and check again. Neither sync command runs the examples.

[Try it with a small page and see the generated Markdown](docs/guides/sync.md) or [see how this project checks its recordings](docs/guides/verification.md#how-this-project-checks-the-gallery).

## Record a walkthrough

You can write either document by hand. To capture the commands and results automatically, run this beside the `shop/` directory from the [CLI example](#try-the-cli-walkthrough). Start with a new filename.

```sh
mdrun init recorded.md 'How much code ships?'
mdrun note recorded.md 'Use LOCmetry 0.12.0 and run mdrun from the directory containing `shop/`. Put `{}` in `shop/package.json`, one line of JavaScript in `shop/src/cart.js` and two lines of test code in `shop/src/cart.test.js`. LOCmetry reads the files without executing them.'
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

*2026-12-13T11:34:56Z by mdrun 0.1.0*
<!-- mdrun-id: be9b2fac-29b7-426a-ba9e-4b7fd8182a21 -->

Use LOCmetry 0.12.0 and run mdrun from the directory containing `shop/`. Put `{}` in `shop/package.json`, one line of JavaScript in `shop/src/cart.js` and two lines of test code in `shop/src/cart.test.js`. LOCmetry reads the files without executing them.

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

A colleague sends you a notebook. You want to find the filter that selects addresses before running anything. Save [the raw notebook](docs/examples/reminders.md?raw=true) as `reminders.md` and try this with just mdrun installed.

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

> Start with `mdrun -h`. Use `mdrun COMMAND --help` for unfamiliar commands. Create `walkthrough.md` to demonstrate the CLI feature you just implemented. Show the default behavior, then run the same input with the new option. Include one edge case a reviewer might miss. Explain each result. Use small, repeatable inputs, list prerequisites and avoid private data or destructive operations. Capture real output with `mdrun exec`. Check it against the requirements, then run `mdrun verify walkthrough.md` and report the outcome.

If the agent needs more detail, the [development build](#install-and-get-help) can read one offline section at a time. Use `mdrun guide documents --sections` to find an ID, then `mdrun guide documents --section ID`.

**For a living notebook**, give the agent a question and a repeatable data source.

> Use mdrun to create a Markdown notebook answering this question. Identify the inputs and explain how to reproduce the analysis. Record the queries and actual results, check the conclusion against the data and explain what would change your answer. Keep private data out of the notebook. Verify it and tell me how to refresh it when new data arrives.

**For a getting-started guide**, ask for a complete task.

> Use mdrun to teach a first-time user how to accomplish one useful task with this CLI. Carry the same example through the commands. Introduce each option when the reader needs it. If you change something, read it back to show the effect. Record actual output and verify the finished guide from a clean starting point.

**For a bug fix**, keep the example that exposed the bug.

> Use mdrun to demonstrate the fixed behavior on the smallest input that used to fail. Include a nearby case that already worked. Explain the difference, capture both results and verify the document. State which behavior you checked independently of replay.

[Plan and review an agent’s walkthrough](docs/guides/authoring.md) or [check the recording in CI](docs/guides/verification.md#check-recordings-in-ci).

## Already using Showboat?

Start with [one of your own recordings](docs/guides/showboat-migration.md#move-your-own-recordings). Keep the original inputs and tools, inspect the commands and run `mdrun verify` on a copy. Ordinary replay needs no conversion, SDK or Showboat installation.

### Replay an existing Showboat guide

[LOCmetry](https://github.com/mbackschat/locmetry) measures source code by language and purpose. Its [comparison walkthrough](https://github.com/mbackschat/locmetry/blob/v0.12.0/docs/cli/compare.md) asks a concrete question. If you add one line of TypeScript, where does the increase show up?

The guide saves a baseline, appends a line to a temporary copy of a sample project and measures it again. `locmetry compare` shows source code rising from **29 to 30 lines** and production code from **20 to 21**. Later, `--member web` narrows the comparison to one part of a workspace.

The original guide was recorded with **Showboat 0.6.1**. You can inspect and replay all seven executable blocks with mdrun, preserving the original Markdown and authoring metadata.

[Run the LOCmetry comparison and migrate your own Showboat guides](docs/guides/showboat-migration.md).

### What mdrun adds to Showboat

The seven [document commands](docs/plans/compatibility.md) follow the Showboat 0.6.1 workflow. You can [refresh output in a separate copy](#record-a-payment) with `verify --output`, recover authoring commands with `extract` and send updates through `SHOWBOAT_REMOTE_URL`. Newly recorded documents identify mdrun. Its command-line parser, help and diagnostics differ from Showboat's.

| When you want to… | What mdrun adds |
| --- | --- |
| Review a folder of walkthroughs before executing them | [Searchable command inventory and full source previews](docs/guides/documents.md#find-inspect-and-recreate), including JSON inventory for agents |
| Publish a reviewed example in a README | [Local inclusions and a read-only freshness check](docs/guides/sync.md) in the development build |
| Find instructions without leaving the terminal | [Offline guides](docs/guides/README.md) and installed manuals |
| Avoid paying for application startup on every call | [Managed sessions](docs/guides/sessions.md) with an adapter supplied by your application |
| Check several independent guides together | [`verify-many`](docs/guides/sessions.md#independent-documents) runs documents in parallel with a shared binding, preserves result order and gives each warm document its own worker |
| Confirm which calls actually reused a worker | [Machine-readable reports](docs/guides/sessions.md) with routing decisions, worker starts and timing |

mdrun is an independent project with no affiliation with or endorsement from Showboat.

## More use cases

Use the [CLI walkthrough](#demonstrate-a-cli-feature) to teach a feature, the [notebook](#keep-a-living-notebook) to explore a question, or the [review steps](#review-the-evidence) to check someone else’s work. A single document can serve all three purposes.

### Show a reviewer what changed on screen

In [Simon Willison’s form demo](https://github.com/simonw/showboat-demos/blob/main/rodney/README.md#form-interaction), you can see the empty form, the completed fields and the result after submission. His browser tool, Rodney, takes the screenshots. A separate command reads the confirmation text from the page.

Try it with [a pickup desk](docs/examples/orders/README.md). The [HTTP response](docs/examples/orders/api.md) says order 42 contains a desk lamp and a USB cable. Can the person packing the order see both? The [browser walkthrough](docs/examples/orders/browser.md) opens the list and reads the item names.

![The expanded packing list shows both items for order 42](docs/examples/orders/8f4664c3-2026-12-13.png)

A reviewer can spot clipped text in the picture. **`mdrun verify` checks the recorded text and skips image blocks.** Rodney takes the screenshots and [`mdrun image` attaches them](docs/examples/orders/README.md#attach-a-picture). Refresh the pictures separately when the layout changes.

### Find a use case

Expand a group for ideas about what to demonstrate and what a reader could check. These are ways to use mdrun with your own tools and inputs. The linked examples show several of them in practice.

<details>
<summary><strong>Executable documentation</strong> — teach a feature, a workflow or a whole application</summary>

| Task | What to put in the document |
| --- | --- |
| [Demonstrate a new option](#demonstrate-a-cli-feature) | Run the default and the new option on identical input. Point out the one result that matters. |
| [Tour a CLI](https://github.com/simonw/sqlite-history-json/blob/main/demos/cli.md) | Introduce the commands by following one dataset from creation to recovery. |
| Write a getting-started tutorial | Take a new user from an empty directory to a result they can recognize. |
| Maintain a collection of feature guides | Give each task a short, independently runnable document. [Search across them](docs/guides/documents.md#find-inspect-and-recreate) when an option changes. |
| Document an end-to-end workflow | Create an item, inspect it, make a change, validate it and read it back. |
| [Demonstrate error handling](docs/guides/verification.md#check-an-exit-status) | Show the rejected input, the diagnostic and the corrected command. Print the exit status if it matters. |
| Explain interacting options | Change one option at a time, then combine them to show which setting takes precedence. |
| [Teach an API](docs/examples/orders/api.md) | Compare a successful lookup with a missing resource. Show the status and the fields a client needs. |
| [Demonstrate a graphical application](#show-a-reviewer-what-changed-on-screen) | Pair screenshots of a user action with the text the application displays afterward. |
| [Illustrate release notes](https://simonwillison.net/2026/feb/17/rodney/) | Link each visible change to a short example readers can try on the release. |
| [Explain an unfamiliar codebase](https://simonwillison.net/guides/agentic-engineering-patterns/linear-walkthroughs/) | Follow a request through the code. Extract the relevant source passages so edits show up on replay. |
| Document an integration | Feed one tool’s export into another and show which fields survive the round trip. |
| Explain configuration | Compare the built-in defaults with a project setting and a command-line override. |
| Guide a migration | Run the old and new commands on the same input. Identify intentional differences. |
| Maintain README examples | Link the README to small executable examples and check that its excerpts still match them. |
| Publish a cookbook | Give each common problem a recipe, sample input and recognizable result. |
| Create training material | Give learners a starting state and a result they can reproduce after an exercise. |

</details>

<details>
<summary><strong>Living notebooks</strong> — investigate a question and revisit the answer</summary>

| Task | What to put in the document |
| --- | --- |
| [Explore a dataset](#keep-a-living-notebook) | Start with a total, break it down and trace an unexpected number to the rows behind it. |
| Explore structured data | Inspect one JSON object, select fields with jq and show how missing values affect the result. |
| Research an unfamiliar API | Reproduce an example from its documentation, then change one request to test an assumption. |
| [Present a data investigation](https://simonwillison.net/2026/feb/17/chartroom-and-datasette-showboat/) | Keep the query and the numbers beside a chart so readers can check the trend. |
| [Refresh a recurring analysis](#record-a-payment) | Keep the query fixed, supply the next dataset and explain the differences before accepting them. |
| Investigate software behavior | Try an empty input, a typical case and a boundary value. Describe the rule that fits the observations. |
| [Diagnose a bug](docs/examples/investigation.md) | Record a hypothesis and the smallest experiment that could disprove it. Keep the surprising result. |
| Compare implementations | Run the same examples through both implementations and isolate where their answers diverge. |
| Evaluate libraries or tools | Try the same real task with each candidate and record the limitations that affect your choice. |
| Test feasibility | Show a proposed approach working on a small case, then probe its most important constraint. |
| Keep a research journal | Append a question, experiment and conclusion for each session. Preserve earlier inputs when history matters. |
| [Profile a codebase](#replay-an-existing-showboat-guide) | Compare two measurements and explain which files account for the difference. |
| Investigate data quality | Find duplicates, missing values or impossible combinations. Include one example of each. |
| Make a calculation reproducible | State the units and assumptions, show intermediate values and check the result against a known case. |
| Investigate an incident | Run diagnostic queries against a sanitized snapshot and reconstruct the sequence of events. |
| Support an architecture decision | Link the decision record to the experiment behind it and state what result would change the decision. |
| Publish a runnable technical article | Give readers an input they can vary and explain how to interpret the resulting change. |

</details>

<details>
<summary><strong>Evidence and verification</strong> — reproduce a result, review a change or check a release</summary>

| Task | What to put in the document |
| --- | --- |
| [Hand off work from a coding agent](#ask-a-coding-agent) | Ask the agent to capture what it ran, what it observed and which cases it left unchecked. |
| [Document exploratory testing](https://simonwillison.net/guides/agentic-engineering-patterns/agentic-manual-testing/) | Exercise a realistic user journey beyond the automated suite and explain what each observation establishes. |
| Support a pull request | Give reviewers a short walkthrough of the changed behavior and the inputs to reproduce it. |
| [Audit accessibility](https://github.com/simonw/showboat-demos/blob/main/datasette-database-page-accessibility-audit/README.md) | Record accessible names, roles and focus behavior alongside screenshots. Flag what still needs human review. |
| [Share live progress](https://simonwillison.net/2026/feb/17/chartroom-and-datasette-showboat/) | With a [compatible receiver](docs/guides/reference.md#remote-delivery), share approved notes, captures and images as the agent records them. Confirm delivery separately. |
| [Check documentation in CI](docs/guides/verification.md#check-recordings-in-ci) | Replay maintained guides with known inputs and retain the failing diff for reviewers. |
| [Check CLI compatibility](#replay-an-existing-showboat-guide) | Replay an unchanged guide against a replacement CLI and investigate each changed result. |
| Qualify a release | Run the documented workflows against the packaged executable. Check statuses and file effects separately. |
| Report a bug | Supply the smallest reproducible input, the observed result and a separate statement of the expected behavior. |
| Accept a bug fix | Verify the original failing case and a neighboring case that should still work. |
| Express acceptance criteria | Agree on an example and its expected result before implementation, then check the finished command against it. |
| Help a customer troubleshoot | Share a repeatable diagnostic using synthetic inputs and explain how to interpret each outcome. |
| Write an operational runbook | Use repeatable, read-only checks and describe the decision each result informs. Keep manual interventions in prose. |
| Check an environment | Exercise the required tools and a small end-to-end operation in a newly prepared environment. |
| Compare platforms | Replay the same inputs on macOS and Linux. Distinguish expected formatting differences from behavior changes. |
| Request independent agent review | Have a second agent inspect the commands, reproduce the result and check it against the original requirements. |

</details>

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

The [CLI walkthrough](#try-the-cli-walkthrough) and [payment notebook](#run-the-notebook) link to their individual files. For the Python, Gradle and browser examples, [download and unpack the source](https://github.com/mbackschat/mdrun/archive/refs/heads/main.zip).

To build your own executable, run this from the unpacked project root with Rust 1.98.1.

```sh
cargo build --release --locked
```

The build produces `target/release/mdrun`. To use it even with Homebrew’s version installed, run `./target/release/mdrun` from the project root or put the build directory first on your `PATH`.

| Task | Command |
| --- | --- |
| Find a command quickly | `mdrun -h` |
| Try a complete recording and replay | `mdrun --help` |
| Look up a command's options | `mdrun verify --help` |
| Read an offline guide | `mdrun guide documents`, `mdrun guide sessions` or `mdrun guide reference` |
| Read the installed manuals | `man mdrun` or `man mdrun-verify` with packaged installs |

**[Unreleased](CHANGELOG.md#unreleased)** features require a current source build.

| Task | Command or option |
| --- | --- |
| Browse guide sections | `mdrun guide sessions --sections` |
| Check the excerpts on this page | `mdrun sync README.md --check` from the project root |
| Read one section | `mdrun guide sessions --section cold-route-reasons` |
| Show the matching line in a multiline command | `mdrun list docs/cli/compare.md --filter=--member --match-excerpt --json` in the LOCmetry checkout |
| Diagnose a slow call | Add [`--trace calls.jsonl`](docs/guides/sessions.md#reading-an-invocation-trace) to a managed run with a new filename |

## Command reference

See the [document guide](docs/guides/documents.md) for examples and the [reference notes](docs/guides/reference.md) for exit codes, paths and environment variables.

| Task | Command | Effect |
| --- | --- | --- |
| Start a demonstration | `init FILE TITLE` | Create a document and refuse an existing file |
| Explain a step | `note FILE [TEXT]` | Append Markdown |
| Run and capture | `exec FILE LANG [CODE]` | Append code and combined output |
| Include an image | `image FILE [INPUT]` | Copy an image beside the document and append its reference |
| Undo the last entry | `pop FILE` | Remove the final note or code/output pair |
| Check the recording | `verify FILE` | Replay and compare recorded output |
| [Maintain a page](docs/guides/sync.md) | `sync FILE... [--check]` | Refresh excerpts or check for differences without writing (development build) |
| Recreate the authoring commands | `extract FILE` | Print a shell script to inspect before running |
| Discover commands | `list FILE...` | Show an inventory, optionally filtered or JSON |
| Inspect one command | `preview FILE BLOCK` | Print complete fenced source without execution |
| Reuse an application | `session --binding FILE -- COMMAND...` | Run an author script with a prepared cooperative binding |
| Verify independent documents | `verify-many --binding FILE FILE...` | Run bounded sessions for independent documents |
| Read offline | `guide [TOPIC]` | Show task guides and reference notes |

Global `--workdir DIR` changes where code executes. Document, image and output paths still resolve from your calling directory. Use `--` before positional values starting with a hyphen.

## Contribute and follow progress

The standard tests inspect the LOCmetry walkthrough and payment notebook offline. To replay them with LOCmetry 0.12.0, SQLite and jq on your path, run `cargo test --locked --test integration bootstrap::readme_ -- --include-ignored`. [Source CI and weekly checks](docs/guides/verification.md#how-this-project-checks-the-gallery) also exercise the other recordings.

```sh
cargo test --locked
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
```

[CI on macOS and Linux](.github/workflows/ci.yml) runs independent tests and compares document behavior with Showboat 0.6.1. Runtime and SDK checks use separately prepared fixtures. The [Rust dependency policy](docs/security.md) requires a 14-day wait for feature releases. Verified security fixes and reviewed bug fixes can be adopted immediately.

| Read | Purpose |
| --- | --- |
| [Contributor instructions](CLAUDE.md) | Coding-agent conventions, also available via the `AGENTS.md` symlink |
| [Documentation index](docs/README.md) | Guides, contracts, SDKs and release instructions |
| [Product contract](docs/PRODUCT.md) | Supported behavior and accepted goals |
| [Implementation plan](docs/PLAN.md) | Outstanding work and qualification evidence |
| [Compatibility](docs/plans/compatibility.md) | Pinned Showboat behavior and intentional differences |
| [Changelog](CHANGELOG.md) | User-visible changes |

LOCmetry inspired the project layout, command help and distribution conventions. mdrun uses the [MIT License](LICENSE) and includes [third-party crate notices](THIRD_PARTY_NOTICES.txt) in its distributions.
