# Check eight views of a guest list with one Python worker

The [badge walkthrough](../../docs/examples/badges.md) shows how to leave email addresses off printed badges. This example adds sorting, column selection and pagination. Ordinary verification starts Python and imports sqlite-utils for each query. A warm session can reuse those imports while still reading the database every time.

## Record the walkthrough

Start at the repository root on macOS or Linux with [mdrun](../../README.md#install-and-get-help) on your PATH and [uv](https://docs.astral.sh/uv/) installed. Use a fresh virtual environment so both routes use the same pinned sqlite-utils installation without extra plugins.

```sh
demo=$(mktemp -d)
uv venv --python 3.12 "$demo/venv"
uv pip install --python "$demo/venv/bin/python" --require-hashes --only-binary :all: -r examples/warm-sqlite-utils/requirements.txt
"$demo/venv/bin/python" examples/warm-sqlite-utils/prepare.py --output "$demo/run"
```

[prepare.py](prepare.py) creates a new directory outside the checkout. It writes two fictional guests to the SQLite database `event.db`, copies the [adapter](worker.py) and [Python SDK](../../sdk/python/README.md), writes `binding.json` and records [eight commands](queries.py) in `badges.md`. The scripts accept `--mdrun /absolute/path/to/mdrun` to select a build. They look on PATH first and fall back to `target/release/mdrun`. Use the same executable for replay.

You can write the Markdown directly. Here the script uses `mdrun init` and `mdrun exec` to capture real output from the ordinary CLI. It runs in `$demo/run` with `$demo/venv/bin` first on PATH. Its second query selects only names and cities with two `-c` options.

```sh
mdrun exec badges.md sh 'sqlite-utils rows event.db guests -c name -c city --table'
```

That command already produced this fragment in `badges.md`.

````markdown
```sh
sqlite-utils rows event.db guests -c name -c city --table
```

```output
name    city
------  ------
Alice   Berlin
Bob     Paris
```
````

## Verify the same file twice

```sh
(
  set -e
  cd "$demo/run"
  mdrun verify badges.md --binding binding.json --mode cold --report cold.json
  mdrun verify badges.md --binding binding.json --require-warm --report warm.json
)
```

Successful verification is quiet. Compare `durations_ms.total` for the elapsed time in milliseconds. The [README demo](../../README.md#try-it-with-python) uses jq to display this value as `elapsed_ms` beside the call counts. In both [reports](../../docs/guides/sessions.md#version-1-reports), check that `outcome` is `success`, `infrastructure_failure` is null and `cleanup.outcome` is `clean`. Expect eight cold calls and zero worker starts in `cold.json`, then eight warm calls and one worker start in `warm.json`.

Inside each session mdrun puts a temporary command named `sqlite-utils` first on PATH. It's a symbolic link to mdrun, which forwards calls to the session. The binding points to the virtual environment's original CLI for cold execution or the copied adapter for warm execution. Keep the environment and prepared files in place. The binding identity includes the launch configuration, interpreter, launcher, copied Python sources and installed package records. mdrun trusts that identity throughout the session.

## Time the walkthrough

The setup copies [compare.py](compare.py) into the prepared directory. Keep the same mdrun executable on PATH. From the repository root with `demo` set as above, run the comparison.

```sh
(cd "$demo/run" && python3 compare.py)
```

The first column numbers the pairs. The second shows which mode ran first. Each row represents two independent verifications of the same eight queries. A cold verification starts eight Python processes. A warm verification starts one worker and shuts it down after the eighth query. No worker survives into the next row.

The script checks every session’s result, cleanup, routing, worker count and application exit statuses. It reads [`durations_ms.total`](../../docs/guides/sessions.md#version-1-reports) from each successful report and converts milliseconds to seconds. Each time includes mdrun setup, application startup, verification and cleanup. Preparing the database and writing the walkthrough happen beforehand.

The median describes a single replay. The total sums all eight replays in each mode, and the speedup divides the cold total by the warm total. All pairs count, even if a warm run takes longer. These measurements depend on the machine, workload and environment.

## Check the adapter

The adapter admits only these eight argument lists. It runs sqlite-utils through Click, the library that handles its command line. The dedicated worker captures process output for one synchronous call at a time, forwards it to that request and checks that the streams and Click context have been restored. A sqlite-utils hook tracks connections so reset can close them before reuse. These checks cover small tables in this controlled environment. They do not establish safe reuse for arbitrary SQL, plugins, concurrent work or large output.

From the repository root, run the [checks](test.py) in a separate temporary directory.

```sh
nice -n 10 "$demo/venv/bin/python" examples/warm-sqlite-utils/test.py
```

They compare all eight tables with literal expectations, check routing and cleanup, and exercise an unsuccessful query followed by a successful read of a replacement database in the same session. Bob's city must change from Paris to Rome. The tests also check that the adapter refuses other arguments and rejects reuse after a cleanup failure.
