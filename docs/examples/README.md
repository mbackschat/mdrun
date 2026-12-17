# Example gallery

Pick a question and open the recording to see the commands and their actual results. To replay it, [install mdrun and unpack the source](../../README.md#install-and-get-help). Run the commands below from the project root unless the setup says otherwise.

| Question | Recording | What you need |
| --- | --- | --- |
| Which fields go to the badge printer? | [Guest list](badges.md) | [Create the database](../../README.md#try-the-cli-walkthrough) with sqlite-utils 4.3. Put the recording beside `event.db` and run `mdrun verify badges.md`. |
| Who still needs a reminder? | [Payment notebook](reminders.md) | SQLite with JSON support, jq and the original [invoices](invoices.sql). Run `mdrun --workdir docs/examples verify docs/examples/reminders.md`. |
| How can a report lose a customer and still get the total right? | [SQL investigation and bar chart](investigation.md) | The same tools and invoices, plus sed. Run `mdrun --workdir docs/examples verify docs/examples/investigation.md`. |
| Is the order ready? What if it does not exist? | [HTTP responses](orders/api.md) | Python 3 and curl. [Start the local server](orders/README.md#start-the-example-server). |
| Can the pickup desk see both items? | [Browser walkthrough with screenshots](orders/browser.md) | The same server and Rodney. [Run the browser example](orders/README.md#run-the-browser-example). |
| How does the last argument to `basename` change the result? | [Filename example from development help](basename.md) | A shell and `basename`. Run `mdrun verify docs/examples/basename.md`. [Try a mismatch](../guides/documents.md#check-changes-without-overwriting-evidence) in a copy. |
| What does the smallest recording look like? | [Greeting](greeting.md) | A shell. Run `mdrun verify docs/examples/greeting.md`. |
| How can a command supply its own sample log? | [Multiline input](grep.md) | A shell and grep. Run `mdrun verify docs/examples/grep.md`. |

`--workdir` lets commands find their inputs beside the recordings. The document path stays relative to the directory you started in. Each recording above expects its original inputs. Use copies for [experiments with new data](../guides/living-notebooks.md).

## Tutorials with their own setup

| Task | Start here |
| --- | --- |
| Teach CLI options through one example | [Compare text order, numeric order and unique scores](../guides/documents.md#showcase-cli-options) |
| Find and inspect a command without installing its tools | [Search a notebook with mdrun alone](../../README.md#inspect-a-notebook-with-mdrun) |
| Check a published Showboat guide unchanged | [Replay the LOCmetry comparison](../guides/showboat-migration.md) |
| Keep a README current without replaying the entire page | [Publish the filename example](../guides/sync.md) |
| Run eight guest queries in one worker | [Try sqlite-utils with the Python SDK](../../examples/warm-sqlite-utils/README.md) |
| Compare ordinary verification with Python worker reuse | [Run the Python demo](warm-python.md#run-the-demo) |

Run only the recordings you have reviewed. Tutorials and README files contain independent recipes, setup instructions and fragments. [Choose explicit files for CI](../guides/verification.md#check-recordings-in-ci).
