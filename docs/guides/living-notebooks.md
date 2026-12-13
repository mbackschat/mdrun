# Keep a living notebook

The [payment notebook](../examples/reminders.md) answers two questions. How much is outstanding, and who needs a reminder? Suppose you also call customers who owe at least 50. Neither of Alice’s invoices reaches 50 on its own. Should Alice get a call?

## Ask a follow-up question

Save the original [invoices.sql](../examples/invoices.sql) and [reminders.md](../examples/reminders.md) in a fresh directory. Run `mdrun verify reminders.md` there with mdrun, the SQLite shell with JSON support and jq installed. The SQL file supplies four fictional invoices and the query. No messages are sent.

Read the query before choosing where to apply the threshold. It first excludes paid invoices and then groups by email. Applying the threshold to individual invoices would miss Alice. Use jq to filter the customer balances that SQLite returns.

You can write the Markdown below directly. To capture the answer in a new notebook instead, run these commands beside the SQL file.

```sh
mdrun init balances.md 'Who owes at least 50?'
mdrun exec balances.md sh "sqlite3 -batch -init /dev/null -json :memory: < invoices.sql |
  jq -r '.[] | select(.due >= 50) | [.email, .due] | @tsv'"
mdrun verify balances.md
```

SQLite starts with an empty in-memory database each time and reads the SQL file again. jq writes the address and balance separated by a tab. Here is the command and result in the new notebook.

````markdown
```sh
sqlite3 -batch -init /dev/null -json :memory: < invoices.sql |
  jq -r '.[] | select(.due >= 50) | [.email, .due] | @tsv'
```

```output
alice@example.org	55
```
````

**Check the answer before adding your conclusion.** Alice owes 40 + 15. Bob has paid and Martin owes 30. Only Alice crosses the threshold. Write that reasoning under the result so the next reader knows why the threshold comes after grouping.

## Decide what should change

Try these experiments separately in copies of the original directory. Keep the original inputs so you can reproduce the first answer.

| Change | Prediction | How to check it |
| --- | --- | --- |
| [Martin pays 30](../../README.md#record-a-payment) | The total falls to 55 and Martin drops off the reminder list. The call list stays the same. | Verify both notebooks. Review the differences in the reminder notebook and check that the call list still passes. |
| Change Alice’s invoice from 15 to 10 | Alice owes exactly 50 and still qualifies. | Run `mdrun verify balances.md`. Expect status 1 because 55 becomes 50. The address should stay. A strict `>` would drop Alice. |
| Omit the grouping step | The total stays at 85 even though the report loses a row. | Follow the [deliberately broken query](../examples/investigation.md). It changes the query in memory and charts the correct balances for comparison. |

## Refresh a notebook

Keep the question, input date or version, units and assumptions with the analysis. Store the input or a repeatable way to obtain it. Each shell block starts fresh, so a variable set in one block is unavailable in the next.

When new data arrives, [write a candidate and review the diff](../../README.md#record-a-payment). Check the changed values against the source, then revisit the explanation, including claims about values that stayed the same. mdrun leaves the prose alone. Keep a dated copy of the old notebook and its inputs if you need to explain earlier decisions.
