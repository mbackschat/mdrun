# Who still needs a payment reminder?

*2026-12-13T12:05:38Z by mdrun 0.1.0*
<!-- mdrun-id: 595012e1-282b-43a6-a1b5-8fa4abd07c8b -->

The [four sample invoices](invoices.sql) include two for Alice and one each for Bob and Martin. We need the total outstanding and one address per customer with an unpaid balance. No messages are sent.

Run `mdrun verify reminders.md` beside `invoices.sql` with the SQLite shell (`sqlite3` with JSON support) and `jq` on your path. Each command reads the file into a fresh in-memory database. SQLite groups the unpaid invoices by email and sends jq one JSON row per customer. The startup options keep prompts and personal settings out of the result.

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
