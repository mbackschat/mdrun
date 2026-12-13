# Write a CLI walkthrough for review

A new option promises to count only production code. A table with one file looks plausible. How do you know the tool saw the test file in the first place?

The [LOCmetry walkthrough](../examples/locmetry.md) puts the test beside the implementation. It measures the same directory twice and changes one option. A reader can check the answer by counting three lines.

## Choose an example that can fail

1. **State the promise.** A production count should exclude a test even when the files share a directory.
2. **Make a mistake visible.** Give the implementation one line and the test two. If the filter keeps the wrong file, both answers still say “one file”. The line counts tell them apart.
3. **Show the default first.** Check that the unfiltered result includes both files, three lines of code and the correct split by purpose.
4. **Change one thing.** Add `--table-purpose production`. Expect one file with one line of code. Keep the directory, configuration and display options fixed.

[Create the shop](../../README.md#try-the-cli-walkthrough), then [record the two calls](../../README.md#record-a-walkthrough). You can also write the command and output fences by hand. Recording with `mdrun exec` saves copying the output. Explain why each number matters in the surrounding prose.

## Review a walkthrough from an agent

Start with a [prompt for the author](../../README.md#ask-a-coding-agent). For a second review, give the reviewer the requirement, document and inputs in a clean directory.

> Read the walkthrough before executing it. Predict the result from the supplied inputs. Identify missing prerequisites, commands that change state and anything that could contact another service. Replay the reviewed commands in isolation. Compare the result with your prediction and report one plausible mistake that the walkthrough would miss.

For the supplied example, inspect the option from the mdrun project root. Only mdrun is needed for this step.

```sh
mdrun list docs/examples/locmetry.md --filter=--table-purpose
mdrun preview docs/examples/locmetry.md 5
```

The current recording puts the filtered command in block 5. Use the number returned by `list` after edits. Read the other blocks too before running the whole file. A filter narrows the inventory only.

## Decide what the evidence supports

The example establishes how LOCmetry treats this pair of JavaScript files. It says nothing about generated code or files with other naming conventions. If one of those cases matters, give it its own small input and a prediction.

For a command that writes a file, read back the changed fields. For a graphical change, pair [screenshots with a text check](../examples/orders/README.md). For an error, [capture the status](verification.md#check-an-exit-status) when it is part of the promise.

Share the tool versions, starting directory, inputs, recording and replay command together. Review both output streams for secrets before sharing. Check [remote delivery settings](reference.md#remote-delivery) before recording if the inputs are sensitive.
