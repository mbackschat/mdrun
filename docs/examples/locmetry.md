# How much code ships?

*2026-12-13T11:19:17Z by mdrun 0.1.0*
<!-- mdrun-id: 4ce7c8d8-500c-4c01-8d27-3e6828a9e12d -->

Count all JavaScript in the shop, including tests.

```sh
locmetry shop --no-user-config --tables-only
```

```output
 ──────────────────────────────────────────────────────────────────────────────────
 Language    Files  Lines  Code │ Comments  Blanks │ Prod.  Test  Other │ Test/prod
 ───────────────────────────────┼──────────────────┼────────────────────┼──────────
 JavaScript      2      3     3 │        0       0 │     1     2      0 │      2.00
 ───────────────────────────────┼──────────────────┼────────────────────┼──────────
 Total           2      3     3 │        0       0 │     1     2      0 │      2.00
```

Now show only production code. The test lives in the same folder.

```sh
locmetry shop --no-user-config --tables-only --table-purpose production
```

```output
 ─────────────────────────────────────────────────────────────
 Language    Files  Lines  Code │ Comments  Blanks │ Comment %
 ───────────────────────────────┼──────────────────┼──────────
 JavaScript      1      1     1 │        0       0 │      0.0%
 ───────────────────────────────┼──────────────────┼──────────
 Total           1      1     1 │        0       0 │      0.0%
```
