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

**[What goes to the badge printer?](#demonstrate-a-cli-feature)** Watch mdrun append a query to a handwritten note, Glow display the Markdown and a replay catch email addresses in place of cities.

![mdrun records the selected columns, Glow displays the Markdown, and verification catches email replacing city](docs/demos/badges.gif)

To try an example, run the individual document named in its instructions. This README includes setup commands and sample output for several independent tasks. Running the whole page would also try to execute those snippets.

| Start here | What you’ll see | Tools for this example |
| --- | --- | --- |
| [Demonstrate a CLI feature](#demonstrate-a-cli-feature) | Can the badge printer get names and cities without email addresses? | mdrun and sqlite-utils |
| [Keep a living notebook](#keep-a-living-notebook) | A customer pays. How much is still due, and who needs a reminder? | mdrun, SQLite and jq |
| [Keep a README up to date](#keep-a-readme-up-to-date) | Does the page still show the reviewed example? | mdrun |
| [Inspect a notebook](#inspect-a-notebook-with-mdrun) | Find and read a command without executing it | mdrun alone |
| [Reuse Python startup](#try-it-with-python) | Can eight queries share one Python worker and still check every answer? | mdrun, Python, sqlite-utils and jq |

Simon Willison [created Showboat to help coding agents demonstrate their work](https://simonwillison.net/2026/feb/10/showboat-and-rodney/). mdrun builds on its document format and [adds searchable commands, previews and parallel verification](#what-mdrun-adds-to-showboat). Optional [JVM, Node and Python SDKs](#connect-your-cli-with-an-sdk) let a CLI [reuse its startup work](#why-i-built-mdrun) across a walkthrough.

[Install mdrun](#install-and-get-help) · [Copy an agent prompt](#ask-a-coding-agent) · [More use cases](#more-use-cases) · [Try warm execution](#try-it-with-python) · [Example gallery](docs/examples/README.md) · [Demo screenplays](docs/demos/README.md) · [Documentation](docs/README.md)

## Use cases

### Demonstrate a CLI feature

An event organizer needs names and cities for conference badges. The registration database also contains private email addresses. Can a reviewer see exactly what the printer will receive?

[Simon Willison’s sqlite-utils](https://sqlite-utils.datasette.io/en/stable/cli.html) is a Python command-line tool for SQLite databases. Its `rows` command displays records, `--table` aligns the columns and each `-c` selects a column. The [walkthrough](docs/examples/badges.md) uses fictional guests. The first call shows all fields so the reviewer can check that the second really excludes email.

<!-- mdrun:include docs/examples/badges.md source checksum=030a6f80a1409f56 -->

````markdown
# What goes to the badge printer?

Run the walkthrough with sqlite-utils 4.3 from the directory containing event.db. The guests table contains the two fictional rows below.

The guest list includes private email addresses.

```sh
sqlite-utils rows event.db guests --table
```

```output
name    city    email
------  ------  -----------------
Alice   Berlin  alice@example.org
Bob     Paris   bob@example.org
```

Send only names and cities to the printer.

```sh
sqlite-utils rows event.db guests -c name -c city --table
```

```output
name    city
------  ------
Alice   Berlin
Bob     Paris
```
````

<!-- /mdrun:include -->

Only the second table goes to the printer. The walkthrough itself contains the full sample data, so use made-up addresses in a public review.

#### Try the CLI walkthrough

Install [mdrun](#install-and-get-help) and [sqlite-utils](https://sqlite-utils.datasette.io/en/stable/installation.html). In an empty directory, make a CSV file and import it as the `guests` table in a new SQLite database named `event.db`.

```sh
printf 'name,city,email\nAlice,Berlin,alice@example.org\nBob,Paris,bob@example.org\n' > guests.csv
sqlite-utils insert event.db guests guests.csv --csv --silent
```

#### Verify the walkthrough

Save [the raw recording](docs/examples/badges.md?raw=true) as **`badges.md`** beside `event.db`, or copy the Markdown above into that file. **Verification executes the commands.** [Inspect unfamiliar documents first](docs/guides/verification.md#inspect-before-running). These two commands only read the sample database.

```sh
mdrun verify badges.md
```

**A match is quiet.** mdrun executes each `sh` block, compares its combined standard output and error with the following `output` block and exits with status `0` when both match.

Now change `-c city` to `-c email` in your copy of `badges.md`. Leave the recorded output alone and rerun `mdrun verify badges.md`. Both versions return two columns and two guests. The **values** reveal what went wrong.

```text
block 5 (exit 0):
  expected: name    city
------  ------
Alice   Berlin
Bob     Paris
  actual:   name    email
------  -----------------
Alice   alice@example.org
Bob     bob@example.org
```

The shell exited successfully (`exit 0`), but the output changed. mdrun exits with status `1` and leaves the document untouched. Restore `-c city` and verify again. [Record this walkthrough yourself](#record-a-walkthrough) or [run a longer version in one Python worker](#try-it-with-python).

### Keep a living notebook

Alice has two unpaid invoices. Bob has paid. Martin has one invoice outstanding. You need to know **how much is due** and **who needs a reminder**. The answers belong together, and tomorrow they might change.

![A payment changes the verified balance from 85 to 55 and removes Martin from the reminder list](docs/demos/reminders.gif)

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
block 2 (exit 0):
  expected: 85
  actual:   55
block 5 (exit 0):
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

The [badge walkthrough](docs/examples/badges.md) belongs in a pull request and on this page. Copy it by hand and the next edit leaves two versions to maintain. Even if the walkthrough passes `mdrun verify`, the README could still show an obsolete option.

Put one line where the example belongs in your README. The path starts at the page’s directory.

```markdown
<!-- mdrun:include docs/examples/badges.md source -->
```

```sh
mdrun sync README.md
```

The result is the [walkthrough shown above](#demonstrate-a-cli-feature), including both tables. The word `source` displays the Markdown in a code block readers can copy. In the local file, mdrun adds a checksum to the opening comment and a closing comment after the excerpt. This page also includes each notebook answer from its own section.

**Two checks catch different mistakes.** If a new sqlite-utils release changes `--table` formatting, replay with that release flags the difference. The README can still match the old recording exactly.

Once you fix and verify the recording, `mdrun sync README.md --check` shows the changed lines with up to three lines of context on each side. Review the diff, run `mdrun sync README.md` and check again. Neither sync command runs the examples.

If someone removes the whole excerpt, the ordinary check has nothing to compare. Require the exact include in CI so a missing or duplicate copy also fails.

```sh
mdrun sync README.md --check --require-include 'docs/examples/badges.md source'
```

To share just part of a section, [mark a named region](docs/guides/sync.md#require-a-named-region) in the source. Run `mdrun guide sync --sections` to find the instructions offline.

To see which excerpts a page uses, run `mdrun sync --list README.md`. Each row shows the page, line, freshness and include selector. Add `--check` to fail on stale or unpublished excerpts. When a required copy is missing or duplicated, mdrun shows the expected selector and the active ones it found.

[Try it with a small page and see the generated Markdown](docs/guides/sync.md) or [see how this project checks its recordings](docs/guides/verification.md#how-this-project-checks-the-gallery).

## Record a walkthrough

You can write either document by hand. To capture real results automatically, run these commands beside [the sample database](#try-the-cli-walkthrough). Start with a new filename.

```sh
mdrun init recorded.md 'What goes to the badge printer?'
mdrun note recorded.md 'Run the walkthrough with sqlite-utils 4.3 from the directory containing event.db. The guests table contains the two fictional rows below.'
mdrun note recorded.md 'The guest list includes private email addresses.'
mdrun exec recorded.md sh 'sqlite-utils rows event.db guests --table'
mdrun note recorded.md 'Send only names and cities to the printer.'
mdrun exec recorded.md sh 'sqlite-utils rows event.db guests -c name -c city --table'
mdrun verify recorded.md
```

`init` creates the document. `note` writes your explanation. `exec` runs the command, prints what it captured and appends the command and result as a pair. Glow is an optional Markdown viewer. Try `glow -p -w 80 recorded.md` or read [the finished walkthrough](docs/examples/badges.md).

<details>
<summary>See the start of the generated Markdown</summary>

````markdown
# What goes to the badge printer?

*2026-12-13T14:14:46Z by mdrun 0.1.0*
<!-- mdrun-id: 1c4c3a57-d5e5-437c-b565-e3044d3f4bd5 -->

Run the walkthrough with sqlite-utils 4.3 from the directory containing event.db. The guests table contains the two fictional rows below.

The guest list includes private email addresses.

```sh
sqlite-utils rows event.db guests --table
```

```output
name    city    email
------  ------  -----------------
Alice   Berlin  alice@example.org
Bob     Paris   bob@example.org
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

> Start with `mdrun --help`. Use `mdrun COMMAND --help` for unfamiliar commands. Create `walkthrough.md` to demonstrate the CLI feature you just implemented. Show the default behavior, then run the same input with the new option. Include one edge case a reviewer might miss. Explain each result. Use small, repeatable inputs, list prerequisites and avoid private data or destructive operations. Capture real output with `mdrun exec`. Check it against the requirements, then run `mdrun verify walkthrough.md` and report the outcome.

For a [worked example of a CLI walkthrough](docs/guides/documents.md#showcase-cli-options), run `mdrun guide documents --section showcase-cli-options`. See how the author uses headings, keeps the input fixed and explains each result. Find [examples by task](docs/guides/documents.md#examples-by-task) with `mdrun guide documents --section examples-by-task`.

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

[Try a published walkthrough with seven executable blocks](docs/guides/showboat-migration.md). It follows a one-line change through a codebase report. The original Showboat recording stays intact.

### What mdrun adds to Showboat

The seven [document commands](docs/plans/compatibility.md) follow the Showboat 0.6.1 workflow. You can [refresh output in a separate copy](#record-a-payment) with `verify --output`, recover authoring commands with `extract` and send updates through `SHOWBOAT_REMOTE_URL`. Newly recorded documents identify mdrun. Its command-line parser, help and diagnostics differ from Showboat's.

| When you want to… | What mdrun adds |
| --- | --- |
| Review a folder of walkthroughs before executing them | [Searchable command inventory and full source previews](docs/guides/documents.md#find-inspect-and-recreate), including JSON inventory for agents |
| Publish a reviewed example in a README | [Local inclusions and a read-only freshness check](docs/guides/sync.md) |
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

Return to the [badge printer](#demonstrate-a-cli-feature). Imagine documenting eight ways to select, sort and limit the guest list. Ordinary verification starts Python and imports sqlite-utils eight times. The [runnable example](examples/warm-sqlite-utils/README.md) provides a Python adapter for just those eight commands. It loads the CLI once and reads the database again on every call.

**17.39 seconds cold, 3.10 seconds warm** across eight replays of the same walkthrough on one Mac. That’s 64 queries per mode. Each warm replay starts its own worker. The [recording notes](docs/demos/README.md#screenplay-3--eight-queries-one-worker) explain how the comparison works.

![Each report shows the elapsed milliseconds and worker counts for eight sqlite-utils queries. Eight more pairs show a 5.6× total speedup on this Mac.](docs/demos/warm.gif)

The [setup script](examples/warm-sqlite-utils/prepare.py) prepares a longer `badges.md`, the sample database and `binding.json` in a new directory. The binding tells mdrun how to launch the regular CLI and the worker. From that directory, run the **same Markdown** both ways and use jq to compare the reports.

```sh
mdrun verify badges.md --binding binding.json --mode cold --report cold.json
mdrun verify badges.md --binding binding.json --require-warm --report warm.json
jq '{outcome, cold_calls, warm_calls, worker_starts, elapsed_ms: .durations_ms.total}' cold.json warm.json
```

Compare `elapsed_ms` in the two results. That’s the label jq gives the [session report’s](docs/guides/sessions.md#version-1-reports) `durations_ms.total` field, which includes startup, verification and cleanup. Look for eight cold calls in the first report, then eight warm calls and one worker start in the second. `--require-warm` fails if a call would have to start a fresh process.

Run the supplied [timing comparison](examples/warm-sqlite-utils/README.md#time-the-walkthrough) in that same directory to get your own results. It alternates which mode goes first and measures complete sessions, including startup and cleanup.

```sh
python3 compare.py
```

Prefer a demo without third-party Python packages? [Run the word counter](docs/examples/warm-python.md#run-the-demo) with `python3 examples/warm-python/run.py` from the source checkout. It also demonstrates parallel verification across two documents.

### When does reuse pay off?

In a [synthetic benchmark](docs/performance.md#current-host-comparison), mdrun verified twenty commands with changing inputs. These are median times for complete sessions over five alternating pairs on macOS arm64, measured on 2026-11-16. They include startup, execution, shutdown and reporting. Application preparation was separate.

| Runtime | Fresh processes | One warm worker | Speedup |
| --- | ---: | ---: | ---: |
| JVM | 1,979 ms | 401 ms | 4.9× |
| Node | 1,852 ms | 358 ms | 5.2× |
| Python | 1,568 ms | 382 ms | 4.1× |

The benchmark uses a different workload from the badge queries and the word counter. Measure your own walkthrough before investing in an adapter. Reuse helps most when initialization accounts for much of the elapsed time.

## Connect your CLI with an SDK

Keep your ordinary command-line entry point. Use a worker SDK to call the same application logic repeatedly. The SDK handles communication and request streams. You write the adapter, decide what can stay initialized and ensure each call finishes without leaking work or state into the next.

| Runtime | What you integrate | Start here |
| --- | --- | --- |
| JVM | An adapter for Java 21 or later that calls your command directly, with the SDK and Jackson jars | [JVM SDK](sdk/jvm/README.md) · [Gradle packaging](examples/gradle-jvm/README.md) · [Output and diagnostics](sdk/jvm/examples/README.md) |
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

Or [download the latest release](https://github.com/mbackschat/mdrun/releases/latest) for macOS Apple Silicon or Linux x86_64/arm64. Check `SHA256SUMS`, then put the extracted `mdrun` binary on your `PATH` or install the Linux `.deb` or `.rpm` package. See [distribution](docs/distribution.md) for platform details.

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
| Check whether a Python, JVM or Node.js CLI can [reuse startup](docs/guides/sessions.md#warm-execution) | `mdrun guide sessions --section warm-execution` |
| Look up a command's options | `mdrun verify --help` |
| Read an offline guide | `mdrun guide documents`, `mdrun guide sync`, `mdrun guide sessions` or `mdrun guide reference` |
| Read the installed manuals | `man mdrun` or `man mdrun-verify` with packaged installs |
| Browse guide sections | `mdrun guide sessions --sections` |
| Check the excerpts on this page | `mdrun sync README.md --check` from the project root |
| Read one section | `mdrun guide sessions --section cold-route-reasons` |
| Show the matching line in a multiline command | `mdrun list docs/examples/reminders.md --filter=.email --match-excerpt --json` in this checkout |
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
| [Maintain a page](docs/guides/sync.md) | `sync FILE... [--check] [--require-include SPEC]` | Refresh excerpts or check for differences without writing |
| Recreate the authoring commands | `extract FILE` | Print a shell script to inspect before running |
| Discover commands | `list FILE...` | Show an inventory, optionally filtered or JSON |
| Inspect one command | `preview FILE BLOCK` | Print complete fenced source without execution |
| Reuse an application | `session --binding FILE -- COMMAND...` | Run an author script with a prepared cooperative binding |
| Verify independent documents | `verify-many --binding FILE FILE...` | Run bounded sessions for independent documents |
| Read offline | `guide [TOPIC]` | Show task guides and reference notes |

Global `--workdir DIR` changes where code executes. Document, image and output paths still resolve from your calling directory. Use `--` before positional values starting with a hyphen.

## Contribute and follow progress

The standard tests inspect the badge walkthrough and payment notebook offline. To replay them with sqlite-utils 4.3, SQLite and jq on your path, run `cargo test --locked --test integration bootstrap::readme_ -- --include-ignored`. [Source CI and weekly checks](docs/guides/verification.md#how-this-project-checks-the-gallery) also exercise the other recordings.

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
