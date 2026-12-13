# The total is right. Why is a reminder missing?

*2026-12-13T12:05:38Z by mdrun 0.1.0*
<!-- mdrun-id: 7ea804ed-59a1-4b0f-82bd-961fdab9a5c4 -->

Reproduce this with `mdrun verify investigation.md` beside the original [invoices.sql](invoices.sql). Use the SQLite shell with JSON support, jq and sed. The [payment notebook](reminders.md) says two customers owe 85 in total. A report that checks only the sum can miss a customer.

## Follow the query

Read the calculation straight from the SQL file. The four input rows are defined above this excerpt. A paid flag of zero means the invoice is open.

```sh
sed -n '/^SELECT/,$p' invoices.sql
```

```output
SELECT email, sum(amount) AS due
FROM invoices
WHERE paid = 0
GROUP BY email
ORDER BY email;
```

## Reproduce the bug

What if the grouping disappears during an edit? Drop that line on the way into SQLite, leaving the file untouched. Without grouping, SQLite aggregates all unpaid invoices together. Count the resulting rows and add their balances with jq. Ignore the email on that combined row because it cannot identify all contributors.

```sh
sed '/^GROUP BY/d' invoices.sql |
  sqlite3 -batch -init /dev/null -json :memory: |
  jq -c '{rows: length, total: map(.due) | add}'
```

```output
{"rows":1,"total":85}
```

## Check the fix

Run the original query with the grouping restored. Check both numbers.

```sh
sqlite3 -batch -init /dev/null -json :memory: < invoices.sql |
  jq -c '{rows: length, total: map(.due) | add}'
```

```output
{"rows":2,"total":85}
```

The total alone would pass in both cases. Check the actual recipients too. Each bar below has one mark per five units, with the exact balance alongside.

```sh
sqlite3 -batch -init /dev/null -json :memory: < invoices.sql |
  jq -r '.[] | [.email, ("█" * (.due / 5)), .due] | @tsv'
```

```output
alice@example.org	███████████	55
martin@example.org	██████	30
```

Alice’s 40 and 15 become one balance of 55. Martin accounts for the remaining 30. Bob’s paid invoice is absent. This checks who receives a reminder as well as how much is owed.
