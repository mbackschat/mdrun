pub const ROOT: &str = "Try it in an empty directory:
    mdrun init demo.md 'Extract a filename from a path'
    mdrun note demo.md 'Remove the directory and file extension.'
    mdrun exec demo.md sh 'basename /reports/sales.csv .csv'
    mdrun verify demo.md

exec records 'sales'. No CSV file is needed. A match exits 0 silently.
Open demo.md. Remove the last .csv argument and rerun mdrun verify demo.md.
The diff shows 'sales' changing to 'sales.csv'. verify exits 1.

Replay can change files. Inspect unfamiliar commands with list and preview.

Showcasing CLI options? Deliver a verified walkthrough.md.
Use init for the title and note for ## task headings. Explain the input.
Use exec to compare the default with each option on that input. After each
result, explain what changed and why it matters. Run verify on the file.
  mdrun guide documents --section showcase-cli-options
  mdrun guide documents --section examples-by-task

Learn more:
  mdrun COMMAND --help            Syntax and examples
  mdrun guide TOPIC --sections    List sections of an offline guide
  mdrun guide TOPIC --section ID  Read one section offline";

pub const INIT: &str = "Example:
  mdrun init demo.md 'Extract a filename from a path'

Adds a title, UTC timestamp and unique ID. Refuses existing files.
Add headings and explanations with note. Record commands with exec.
For a worked example, see mdrun guide documents --section showcase-cli-options";

pub const NOTE: &str = "Examples:
  mdrun note demo.md '## Extract a filename'
  mdrun note demo.md 'Remove the directory and file extension.'
  printf '%s\\n' 'Keep the original file.' | mdrun note demo.md

Explain the input and option before exec. Interpret the output afterward.
See mdrun guide documents --section showcase-cli-options
Use mdrun pop demo.md to undo the last entry.";

pub const EXEC: &str = "Examples:
  mdrun exec demo.md sh 'basename /reports/sales.csv .csv'
  mdrun exec demo.md python3 'print(2 + 2)'

The program reads EOF on stdin unless its code provides input.
exec prints and records combined stdout and stderr, even on failure.
It returns the program's exit status. Undo with mdrun pop demo.md.

Recordings need no SDK by default. For repeated Python, JVM or Node.js calls,
opt in to a warm session with an SDK adapter and mdrun session --binding.
Without an adapter, ask the user before recording whether to run normally
or add SDK support to share startup.
For a binding named mytool, use sh 'mytool' here. 'python3 tool.py' bypasses it.
See mdrun guide sessions --section warm-execution";

pub const IMAGE: &str = "Examples (screenshot.png must exist):
  mdrun image demo.md screenshot.png
  mdrun image demo.md '![Application screenshot](screenshot.png)'

Copies PNG, JPG/JPEG, GIF or SVG beside the document with a generated name.
The source path is relative to the caller's directory even with --workdir.
Removing the entry with pop leaves the copied file in place.";

pub const POP: &str = "Example:
  mdrun pop demo.md

Removes the final note, code/output pair or image entry. Copied images stay
on disk. Earlier entries and unmanaged source remain intact.";

pub const SYNC: &str = "Put this line in README.md, then run the commands below:
  <!-- mdrun:include docs/demo.md -->
  mdrun sync README.md
  mdrun sync README.md --check

Write only the opening line. The first sync automatically adds the
closing marker <!-- /mdrun:include --> and a checksum to detect local edits.

Paths are relative to the page. Use docs/demo.md#results for one section.
Add source before --> to display literal Markdown. Edit the source file.
List includes and freshness with mdrun sync --list README.md.

To require that example in CI, even if its comments are deleted:
  mdrun sync README.md --check --require-include docs/demo.md

Use docs/demo.md region=intro to copy a named part of the source.
See mdrun guide sync --section require-a-named-region.";

pub const VERIFY: &str = "Examples:
  mdrun verify demo.md
  mdrun verify demo.md --output candidate.md

Replay skips images. Commands without recorded output still run.
verify checks output only. Program exit codes can differ. Side effects persist.
A match exits 0 silently. A diff shows the block and its interpreter status.
Diffs and errors exit 1.
--output writes updated captures even on a mismatch. Review the copy before
replacing the original. Using the input path as --output updates it in place.

Warm replay for a Python, JVM or Node.js CLI with an SDK adapter:
  mdrun verify demo.md --binding binding.json --require-warm --report warm.json

The default mode with --binding is fast. Eligible calls share startup.
Use --mode cold instead of --require-warm to start fresh processes.
Check warm_calls in the report. --require-warm applies only to forwarded calls.
See mdrun guide sessions --section warm-execution";

pub const EXTRACT: &str = "Examples:
  mdrun extract demo.md
  mdrun extract demo.md --filename rebuilt.md > rebuild.sh

extract prints commands without running them. Inspect the script before use.
Running it executes the recorded commands again and captures fresh output.";

pub const LIST: &str = "Examples:
  mdrun list demo.md
  mdrun list demo.md --filter basename --match-excerpt --json

Filters are literal and case-sensitive. Commands without output are included.
JSON includes file, block, line, heading, interpreter and summary.
--match-excerpt adds match_excerpt (line, kind, text) or null for empty source.
Pass block to preview. Edits can change block numbers.
See mdrun guide documents --section find-inspect-and-recreate for fields.";

pub const GUIDE: &str = "Examples:
  mdrun guide documents --section examples-by-task
  mdrun guide documents --sections
  mdrun guide documents --section first-recording
  mdrun guide sessions --section warm-execution
  mdrun guide sync --sections

Omit section options to read the whole topic. Repository links point to
the release tag for this version.";

pub const PREVIEW: &str = "Example with the document from mdrun --help:
  mdrun list demo.md --json
  mdrun preview demo.md 2

Use the block number from list. Counting starts at zero and includes prose
and output. The original fenced source keeps its spacing and line endings.";

pub const SESSION: &str = "Example with a prepared binding and your author script:
  mdrun session --binding binding.json --report session.json -- sh author.sh

Put your mdrun exec calls in author.sh. Use the binding's command name in sh.
The session puts that command first on PATH. Eligible calls share at most
one sequential worker. Check warm_calls and worker_starts in session.json.
Cold mode uses the packaged launcher without a worker.
Accepted calls are never retried. Infrastructure or cleanup failure fails the
session even if the script hides an error.
Keep children in their assigned process group. Job control (set -m), separate
groups and daemonization are unsupported and may go undetected.
For SDK setup and replay, see mdrun guide sessions --section warm-execution";

pub const VERIFY_MANY: &str = "Example with a prepared binding and independent documents:
  mdrun verify-many --binding binding.json --jobs 2 --report batch.json \\\n    -- first.md second.md

Each started document gets its own session and at most one worker.
Slots include startup and cleanup. Failure stops new sessions. Healthy sessions
finish within their deadlines unless batch custody fails. Reports include every
requested document, even those skipped.
Reserved resources limit concurrency to 1 unless you allow sharing. Reservations
span the batch. Keep children in their assigned process group.
stdin reads EOF. Recordings stay unchanged. Output spools to disk without a
quota and prints in input order. Slow documents can delay later output.
See mdrun guide sessions --section independent-documents.";
