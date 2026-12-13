# How much code ships?

*2026-12-13T11:34:56Z by mdrun 0.1.0*
<!-- mdrun-id: be9b2fac-29b7-426a-ba9e-4b7fd8182a21 -->

Use LOCmetry 0.12.0 and run mdrun from the directory containing `shop/`. Put `{}` in `shop/package.json`, one line of JavaScript in `shop/src/cart.js` and two lines of test code in `shop/src/cart.test.js`. LOCmetry reads the files without executing them.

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
