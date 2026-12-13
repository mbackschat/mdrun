# What would Git remove?

*2026-12-13T11:05:12Z by mdrun 0.1.0*
<!-- mdrun-id: ed763d35-2156-47c4-9ca1-0abfb71df442 -->

Preview a cleanup, including untracked directories.

```sh
git -C sample clean -n -d
```

```output
Would remove notes.txt
```

Only ignored files this time. Watch out for the local configuration.

```sh
git -C sample clean -n -d -X
```

```output
Would remove .env
Would remove build/
```

Limit the preview to the build directory.

```sh
git -C sample clean -n -d -X -- build/
```

```output
Would remove build/
```
