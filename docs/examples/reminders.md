# Who still needs a payment reminder?

*2026-12-13T11:19:41Z by mdrun 0.1.0*
<!-- mdrun-id: c31eedef-d7a7-45b2-848a-175c7416d539 -->

The [four sample invoices](invoices.sql) include two for Ari and one each for Bea and Cam. We need the total outstanding and one address per customer with an unpaid balance. No messages are sent.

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

Ari owes 40 + 15 and Cam owes 30. Bea has paid, so the total is 85.

## Who should hear from us?

Use the same query. The filter reads the email field of each row and `-r` prints plain text without JSON quotes.

```sh
sqlite3 -batch -init /dev/null -json :memory: < invoices.sql |
  jq -r '.[].email'
```

```output
ari@example.org
cam@example.org
```

Ari appears once even though two invoices are outstanding. Before using a refreshed list, check the new balances against the source invoices and update the explanation above.
