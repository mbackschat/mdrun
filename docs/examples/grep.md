# Find errors in a log

*2026-12-12T22:41:28Z by mdrun 0.1.0*
<!-- mdrun-id: 0dad3373-72b2-45f2-ae0b-2e99cb76557e -->

Use `-i` to ignore case and `-n` to show line numbers.

```sh
grep -in error <<'LOG'
INFO ready
ERROR timeout
error retry
LOG

```

```output
2:ERROR timeout
3:error retry
```
