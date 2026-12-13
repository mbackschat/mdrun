# Who still needs a payment reminder?

*2026-12-13T11:12:14Z by mdrun 0.1.0*
<!-- mdrun-id: a931cd07-0c04-4771-99e0-4031a0a543f0 -->

Ari has two unpaid invoices, Bea has paid and Cam has one invoice outstanding. We want to see the totals first, then produce one email address per customer. This walkthrough sends no messages.

Run `mdrun verify docs/examples/reminders.md` from the mdrun checkout root with the SQLite command-line shell (`sqlite3` with `-json` support) and the JSON processor `jq` on your path. The [sample query](invoices.sql) supplies four fictional invoices, selects unpaid rows and adds up the amounts for each email address. No existing database or network connection is required.

## Check the totals

SQLite reads the query from the file into a temporary in-memory database. `-batch` runs the commands without prompts and `-init /dev/null` skips personal startup settings.

```sh
sqlite3 -batch -init /dev/null :memory: < docs/examples/invoices.sql
```

```output
ari@example.org|55
cam@example.org|30
```

Ari owes 40 + 15, and Cam owes 30. Make the columns clear for a reviewer. `-header` adds the column names and `-separator` sets the text between them.

```sh
sqlite3 -batch -init /dev/null -header -separator ' | ' :memory: < docs/examples/invoices.sql
```

```output
email | due
ari@example.org | 55
cam@example.org | 30
```

## Get the recipient list

Keep the query unchanged. With `-json`, SQLite names each value so another program can select the email field without depending on column order. The pipe sends that JSON to jq. Its filter `.[].email` reads each address.

```sh
sqlite3 -batch -init /dev/null -json :memory: < docs/examples/invoices.sql |
  jq '.[].email'
```

```output
"ari@example.org"
"cam@example.org"
```

Those are JSON strings. Use `-r` for raw text that another command can read one line at a time.

```sh
sqlite3 -batch -init /dev/null -json :memory: < docs/examples/invoices.sql |
  jq -r '.[].email'
```

```output
ari@example.org
cam@example.org
```

Ari appears once, and Bea is absent. To see the commands that would record this walkthrough under a new name, run `mdrun extract docs/examples/reminders.md --filename my-reminders.md`. Inspect the script before running it.
