# Terminal demos for the README

Each demo answers one question. The [recording script](../../scripts/record_demos.py) runs the commands, checks the expected exit statuses and puts the actual output on a fixed timeline. The captions and simulated typing guide the reader. Playback time says nothing about command performance.

| Question | Watch | Replay in a terminal | Try the task |
| --- | --- | --- | --- |
| Can a reviewer catch a private field in an export? | [Badge export](badges.gif) | [badges.cast](badges.cast) | [CLI walkthrough](../../README.md#demonstrate-a-cli-feature) |
| What needs review after a payment? | [Living notebook](reminders.gif) | [reminders.cast](reminders.cast) | [Payment notebook](../../README.md#keep-a-living-notebook) |
| Did the eight queries share one worker, and how much time did that save? | [Warm Python](warm.gif) | [warm.cast](warm.cast) | [Python adapter](../../examples/warm-sqlite-utils/README.md) |

## Screenplay 1 — What goes to the badge printer?

The short film starts with a handwritten title and a sentence in `badge.md`. The [full walkthrough](../examples/badges.md) also shows the unfiltered data, so its selected query has a different block number. Both use fictional addresses.

| Start | Action | Why show it |
| --- | --- | --- |
| 0 s | Read the note, then use `mdrun exec` to append the name and city query. | Readers can see exactly what they supply and what mdrun captures. |
| 7 s | Open the result with Glow at 72 columns. | A reviewer can read the entire example on one screen. The explicit dark style keeps the colors stable. |
| 14 s | Show the Markdown source, then verify the same file. | The fences explain how the check travels with the document. The shell prints a confirmation only when verification succeeds. |
| 21 s | Use sed to substitute email for city in a copy and verify it. | The row and column counts stay the same. The unexpected email addresses make the mistake clear. |

## Screenplay 2 — Who still owes us money?

The example uses a copy of the [notebook](../examples/reminders.md) and its [four invoices](../examples/invoices.sql). The script prepares `paid.sql` by changing only Martin’s paid flag.

| Start | Action | Why show it |
| --- | --- | --- |
| 0 s | Verify both answers and read the sentence about Martin. | Establish who owes the original 85 before changing anything. |
| 8 s | Replace the input, then use `verify --output updated.md`. | One payment changes two answers. A difference returns status 1 and leaves the original intact. |
| 16 s | Verify the new copy and read the same sentence again. | The new balance is 55, yet the explanation still says 85. A person needs to revise the conclusion. |

## Screenplay 3 — Eight queries, one worker

The [setup](../../examples/warm-sqlite-utils/prepare.py) supplies a longer `badges.md`, the sample database and a binding for the regular launcher and the adapter. Both runs use those same files.

| Start | Action | Why show it |
| --- | --- | --- |
| 0 s | Verify in cold mode. Use jq to display the call counts and elapsed milliseconds together. | The viewer can read the duration and confirm that all eight calls started fresh. |
| 10 s | Verify the same document with `--require-warm` and show the same fields. | Eight warm calls and one worker start explain the timing difference. A fallback would fail this check. |
| 21 s | Run [compare.py](../../examples/warm-sqlite-utils/compare.py) and hold the results for eight seconds. | Showing every pair reveals the variation. The median answers how long one replay takes. The totals answer how long eight take. |

The first two scenes use jq to label `durations_ms.total` as `elapsed_ms`. This puts the time for one complete session next to the worker count that explains it.

The final scene measures eight new pairs, alternating which mode goes first. Every session reads the same document. Each warm session starts a fresh worker. This comparison uses the [reported session totals](../guides/sessions.md#version-1-reports). The two introductory runs, typing and reading pauses are excluded.

The 2026-12-13 recording used the environment below and the local release executable (SHA-256 `bc98c62cf098017573cdb5bf9513df8d3d5d051336937472767cc40154c3220a`) on macOS 27.2.1 arm64. The [saved cast](warm.cast) retains all 16 observations. [Measure your own machine](../../examples/warm-sqlite-utils/README.md#time-the-walkthrough) or see the separate [synthetic benchmark](../performance.md). The [adapter tests](../../examples/warm-sqlite-utils/test.py) also change the database during a session and check the new result.

## Replay without running commands

From the repository root, play the saved [asciicast](https://docs.asciinema.org/manual/asciicast/v2/) files with asciinema. Playback needs no database, Python adapter or mdrun installation.

```sh
asciinema play docs/demos/badges.cast
asciinema play docs/demos/reminders.cast
asciinema play docs/demos/warm.cast
```

The GIFs use [agg 1.9.0](https://github.com/asciinema/agg/releases/tag/v1.9.0) with the Menlo font on macOS, 18 px text and the GitHub dark theme. The final hold is five seconds for the first two demos and eight for the timing table. Put `agg` on PATH and check the GIF bytes against the saved timelines with Python 3.12 or later.

```sh
python3 scripts/record_demos.py --render-only
```

## Recreate from real command output

Use the repository root and a clean virtual environment. The reference capture used macOS arm64, CPython 3.12.16, sqlite-utils 4.3 with the [locked dependencies](../../examples/warm-sqlite-utils/requirements.txt), Glow 3.1.0, SQLite 3.54.0, jq 1.8.2 and the local mdrun release build. Put mdrun, Glow, sqlite3, jq and agg on PATH.

```sh
demo=$(mktemp -d)
uv venv --python 3.12 "$demo/venv"
uv pip install --python "$demo/venv/bin/python" --require-hashes --only-binary :all: -r examples/warm-sqlite-utils/requirements.txt
nice -n 10 "$demo/venv/bin/python" scripts/record_demos.py
```

The default check stages fresh inputs outside the checkout and runs all scenes. It compares the first two casts byte for byte. For the Python demo it checks the fresh sessions and compares the timeline and output, allowing only the two `elapsed_ms` values and the final table’s measured seconds and speedup to vary. It renders the saved sample and checks all three GIFs byte for byte. The tracked files stay untouched. Different fonts or renderer versions can change GIF bytes.

For an intentional revision, change the relevant example or the recording script and update its screenplay. Running the same command with `--update` captures a new timing sample too. Review the diff, update the [README comparison](../../README.md#try-it-with-python) to match and watch each scene. Run the default check again before committing. The script rejects overflowing scenes and GIFs larger than 160 KiB each. Keep prompts, fixture names and pauses fixed. Never hand-edit captured output or add local paths or timestamps to a scene.

The recording script removes its temporary inputs. Remove the disposable virtual environment you created when finished.
