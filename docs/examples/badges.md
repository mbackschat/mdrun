# What goes to the badge printer?

*2026-12-13T14:14:46Z by mdrun 0.1.0*
<!-- mdrun-id: 1c4c3a57-d5e5-437c-b565-e3044d3f4bd5 -->

Run the walkthrough with sqlite-utils 4.3 from the directory containing event.db. The guests table contains the two fictional rows below.

The guest list includes private email addresses.

```sh
sqlite-utils rows event.db guests --table
```

```output
name    city    email
------  ------  -----------------
Alice   Berlin  alice@example.org
Bob     Paris   bob@example.org
```

Send only names and cities to the printer.

```sh
sqlite-utils rows event.db guests -c name -c city --table
```

```output
name    city
------  ------
Alice   Berlin
Bob     Paris
```
