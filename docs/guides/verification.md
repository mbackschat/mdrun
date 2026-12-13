# Review a recording and check it in CI

A successful replay means the recorded text matched. To see the limit of that check, open the [invoice investigation](../examples/investigation.md). Both the intentionally broken query and the correct one produce 85. Both verify. Only the row count and addresses reveal the missing customer.

## Inspect before running

Use [inventory and preview](../../README.md#inspect-a-notebook-with-mdrun) to read unfamiliar commands. Check their inputs, interpreters, working directory, network access and file effects. Review scripts the commands load, too. Run trusted recordings in a disposable workspace with only the permissions they need. A document can execute arbitrary code, including commands without recorded output.

| Evidence | What to check |
| --- | --- |
| Command with an adjacent `output` block | mdrun compares combined standard output and error. Check the captured values against the requirement independently. |
| Command with no recorded output | It runs during replay. Add a read-back command with an expected result for any important effect. |
| Error demonstration | Include the application status in the capture if the caller relies on it. |
| Screenshot | [Review the picture separately](../examples/orders/README.md#attach-a-picture) and record a text check for the behavior. |
| Interpretation in prose | Review it after refreshing any result. |

## Check an exit status

A script expects an order to have a status. What happens when that field is missing? With jq, both `jq ".status"` and `jq -e ".status"` print `null` for an empty object. Only the second reports failure through its exit status.

In an empty directory with jq and mdrun installed, capture the status immediately after the pipeline. The shell’s `$?` holds the last command’s status. Single quotes around the shell program defer expansion until the recorded code runs.

```sh
mdrun init check.md 'Did jq reject the missing field?'
mdrun exec check.md sh 'printf "{}\n" | jq -e ".status"
printf "exit=%s\n" "$?"'
mdrun verify check.md
```

You can also write this fragment yourself. The recording commands capture the output for you.

````markdown
```sh
printf "{}\n" | jq -e ".status"
printf "exit=%s\n" "$?"
```

```output
null
exit=1
```
````

Remove just `-e` in the recorded command and verify again. The first output line still matches, but the second changes to `exit=0`. That difference makes verification fail. The diff header shows the shell's exit status. The final `printf` succeeds in both cases, so you need the captured status to see what happened to jq.

## Check recordings in CI

Run an explicit set of recordings in a shell step. This example starts at the root of the unpacked mdrun source with mdrun, SQLite with JSON support, jq and sed installed. Both recordings read the original [invoices.sql](../examples/invoices.sql). The [gallery](../examples/README.md) lists the tools and setup for other examples.

```sh
set -eu
mdrun --workdir docs/examples verify docs/examples/reminders.md
mdrun --workdir docs/examples verify docs/examples/investigation.md
```

The shell stops at the first failure. Keep stdout for the diff and stderr for diagnostics. Piping through a log formatter can hide the verifier’s status. Avoid scanning every Markdown file because tutorials include unrelated setup and alternative commands.

- **Status 0** means the recorded comparisons passed. Check any other required effects separately.
- **Status 1** can mean changed output or a document or execution error. Read both streams and check versions, inputs and paths before updating the recording.
- **Status 2** indicates invalid CLI usage. Check the installed version and command syntax.

For an intended change, [write a separate candidate](../../README.md#record-a-payment) locally. A mismatch still exits 1 with `--output`. Keep the reviewed baseline until you have checked the candidate and its prose.

Ordinary checks need no adapter. For independent documents that share a prepared application binding, [verify-many](sessions.md#independent-documents) can run them in parallel. See the [exit status reference](reference.md#exit-status) for recording and managed runs.

## How this project checks the gallery

The [README](../../README.md#keep-a-readme-up-to-date) includes the badge walkthrough and two sections from the payment notebook. Source CI uses `mdrun sync README.md --check` with a separate `--require-include` for each of those three excerpts. Deleting a copy, duplicating it or leaving it stale fails the check without executing the page. [Try the publishing workflow](sync.md).

[Source qualification](../../.github/workflows/qualification.yml) runs the [local recording checks](../../tests/check_recordings.py) on Linux. They compare the recorded answers with separate expectations and replay the commands, including a real HTTP lookup on a temporary local server. A separate test changes one invoice and checks both new answers. The [badge check](../../tests/integration/bootstrap.rs) exercises the README setup, both tables and an intentional disclosure using fictional addresses. The [warm Python example](../../examples/warm-sqlite-utils/README.md) checks the same eight queries with and without worker reuse.

[Latest recording tools](../../.github/workflows/recordings.yml) runs weekly and on demand. One job tries the README badge export with the latest stable sqlite-utils. Another opens the pickup page with the latest stable Rodney. The jobs log the versions. The browser job also verifies the release archive digest. Browser checks cover text and interaction. The local checks also look for the two PNG attachments. [Review the screenshots](../examples/orders/README.md#attach-a-picture) by eye.

If sqlite-utils changes `--table` formatting, the walkthrough should fail even if the README still matches the saved recording. Check the release and the command first. If the change is intentional, find a supported way to keep the result reproducible, record it again and check the fields. Keep the example’s tool version accurate. These jobs never update the files.
