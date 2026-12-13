# Who still needs a payment reminder?

*2026-12-13T12:05:38Z by mdrun 0.1.0*
<!-- mdrun-id: 595012e1-282b-43a6-a1b5-8fa4abd07c8b -->

The [four sample invoices](invoices.sql) include two for Alice and one each for Bob and Martin. We need the total outstanding and one address per customer with an unpaid balance. No messages are sent.

Run `mdrun verify reminders.md` beside `invoices.sql` with the SQLite shell (`sqlite3` with JSON support) and `jq` on your path. Each command reads the file again, so the notebook works offline without a running database.

## How much is outstanding?

The SQL groups unpaid invoices by email address and names the balance `due`. SQLite uses a fresh in-memory database and passes the results to jq as JSON. The filter collects the balances and adds them. The startup options keep prompts and personal settings out of the result.

```sh
sqlite3 -batch -init /dev/null -json :memory: < invoices.sql |
  jq 'map(.due) | add'
```

```output
85
```

Alice owes 40 + 15 and Martin owes 30. Bob has paid, so the total is 85.

## Who should hear from us?

Use the same query. The filter reads the email field of each row and `-r` prints plain text without JSON quotes.

```sh
sqlite3 -batch -init /dev/null -json :memory: < invoices.sql |
  jq -r '.[].email'
```

```output
alice@example.org
martin@example.org
```

Alice appears once even though two invoices are outstanding. Before using a refreshed list, check the new balances against the source invoices and update the explanation above.
