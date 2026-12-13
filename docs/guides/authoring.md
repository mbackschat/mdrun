# Write a CLI walkthrough for review

A reviewer needs to know whether a badge export includes private email addresses. If the sample has no email column, even a broken export can look right.

The [badge walkthrough](../examples/badges.md) runs sqlite-utils twice against the same table. The first call establishes that the sample contains email. The second shows what reaches the printer.

## Choose an example that can fail

1. **State the promise.** Each badge should contain only the guest’s name and city.
2. **Make a mistake visible.** Use fictional guests with clearly distinguishable names, cities and email addresses.
3. **Show the default first.** Check that both guests and all three fields appear.
4. **Change one thing.** Select `-c name -c city`. Check the values as well as the headers. A command that selects email instead of city would still return two columns.

[Create the guest list](../../README.md#try-the-cli-walkthrough), then [record the two calls](../../README.md#record-a-walkthrough). You can also write the command and output fences by hand. Recording with `mdrun exec` saves copying the output.

## Review a walkthrough from an agent

Start with a [prompt for the author](../../README.md#ask-a-coding-agent). For a second review, give the reviewer the requirement, document and inputs in a clean directory.

> Read the walkthrough before executing it. Predict the result from the supplied inputs. Identify missing prerequisites, commands that change state and anything that could contact another service. Replay the reviewed commands in isolation. Compare the result with your prediction and report one plausible mistake that the walkthrough would miss.

For the supplied example, inspect the option from the mdrun project root. Only mdrun is needed for this step.

```sh
mdrun list docs/examples/badges.md --filter=city
mdrun preview docs/examples/badges.md 5
```

The current recording puts the filtered command in block 5. Use the number returned by `list` after edits. Read the other blocks too before running the whole file. A filter narrows the inventory only.

## Decide what the evidence supports

The example checks the fields printed for two guests. It says nothing about missing cities or names containing commas. If one of those cases matters, give it its own small input and a prediction.

For a command that writes a file, read back the changed fields. For a graphical change, pair [screenshots with a text check](../examples/orders/README.md). For an error, [capture the status](verification.md#check-an-exit-status) when it is part of the promise.

Share the tool versions, starting directory, inputs, recording and replay command together. Review both output streams for secrets before sharing. Check [remote delivery settings](reference.md#remote-delivery) before recording if the inputs are sensitive.
