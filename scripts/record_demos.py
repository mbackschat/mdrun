"""Capture real CLI sessions on a fixed timeline and check or update the README demos."""

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
DEMOS = ROOT / "docs/demos"
EXAMPLES = ROOT / "docs/examples"
SGR = re.compile(r"\033\[[0-9;]*m")


class Recording:
    """Use a scripted terminal clock so process scheduling never changes the playback."""

    def __init__(self, cwd, rows=15, cols=90):
        self.cwd = cwd
        self.rows = rows
        self.cols = cols
        self.frames = [{"version": 2, "width": cols, "height": rows}]
        self.ms = 0

    def write(self, text):
        self.frames.append([self.ms / 1000, "o", text.replace("\n", "\r\n")])

    def scene(self, title):
        self.write(f"\033[?25l\033[2J\033[H\n  \033[1;36mmdrun\033[0m   \033[1;37m{title}\033[0m\n\n")
        self.line = 4
        self.ms += 500

    def run(self, command, *, status=0, hold=1500, timeout=30):
        result = subprocess.run(["/bin/sh", "-ec", command], cwd=self.cwd, text=True,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=timeout)
        if result.returncode != status:
            raise RuntimeError(f"{command} returned {result.returncode}\n{result.stdout}")
        self.write("  \033[1;32m$\033[0m ")
        for i in range(0, len(command), 4):
            self.ms += 90
            self.write(command[i:i + 4])
        self.ms += 300
        self.write("\n")
        lines = result.stdout.splitlines()
        self.line += 1 + len(lines)
        if self.line > self.rows or len(command) + 4 >= self.cols:
            raise ValueError(f"scene too large at {command}: {self.line} lines")
        if lines:
            self.ms += 250
            for line in lines:
                if len(SGR.sub("", line)) + 4 >= self.cols:
                    raise ValueError(f"output too wide: {line!r}")
            self.write("".join(f"    {line}\n" for line in lines))
        self.ms += hold
        return result.stdout

    def save(self, path):
        path.write_text("".join(json.dumps(frame, separators=(",", ":")) + "\n"
                                for frame in self.frames), encoding="utf-8")


def badges(work):
    # Starting with handwritten prose keeps init's live timestamp out of the picture.
    source = (EXAMPLES / "badges.md").read_text()
    title, _, body = source.split("\n\n", 2)
    (work / "badge.md").write_text(title + "\n\nSend only names and cities to the printer.\n")
    tape = Recording(work, rows=22)
    tape.scene("01   Record just the fields the printer needs")
    tape.run("cat badge.md", hold=1100)
    tape.run("mdrun exec badge.md sh 'sqlite-utils rows event.db guests -c name -c city --table'", hold=2600)
    if not body.endswith((work / "badge.md").read_text().split("\n\n", 1)[1]):
        raise ValueError("badge recording diverged from the walkthrough")
    tape.scene("02   Read the Markdown you just created")
    tape.run("glow -s dark -w 72 badge.md", hold=4600)
    tape.scene("03   The same Markdown is an executable check")
    tape.run("cat badge.md", hold=1900)
    tape.run("mdrun verify badge.md && echo 'Matches the recording'", hold=2400)
    tape.scene("04   A later edit selects email instead of city")
    tape.run("sed 's/-c city/-c email/' badge.md > edited.md", hold=600)
    diff = tape.run("mdrun verify edited.md", status=1)
    if "expected: name    city" not in diff or "actual:   name    email" not in diff:
        raise ValueError(diff)
    return tape


def reminders(work):
    for name in ("invoices.sql", "reminders.md"):
        shutil.copyfile(EXAMPLES / name, work / name)
    sql = (work / "invoices.sql").read_text()
    (work / "paid.sql").write_text(sql.replace("'martin@example.org', 30, 0", "'martin@example.org', 30, 1"))
    tape = Recording(work)
    tape.scene("01   Who still owes us money?")
    tape.run("mdrun verify reminders.md && echo 'Both answers match'", hold=1300)
    tape.run("grep 'Martin owes' reminders.md", hold=3100)
    tape.scene("02   Martin pays 30. Check the same notebook again.")
    tape.run("cp paid.sql invoices.sql", hold=600)
    diff = tape.run("mdrun verify reminders.md --output updated.md", status=1, hold=4400)
    if "expected: 85\n  actual:   55" not in diff or not diff.endswith("  actual:   alice@example.org\n"):
        raise ValueError(diff)
    tape.scene("03   The numbers match. The explanation still needs review.")
    tape.run("mdrun verify updated.md && echo 'Updated answers match'")
    prose = tape.run("grep 'Martin owes' updated.md")
    if "Martin owes 30" not in prose or "total is 85" not in prose:
        raise ValueError(prose)
    return tape


def warm(work):
    tape = Recording(work, rows=20, cols=102)
    fields = "{outcome, cold_calls, warm_calls, worker_starts, elapsed_ms: .durations_ms.total}"
    for index, (mode, option, title) in enumerate((
        ("cold", "--mode cold", "Start Python for each query"),
        ("warm", "--require-warm", "Run the same eight queries in one worker"),
    ), 1):
        tape.scene(f"0{index}   {title}")
        tape.run(f"mdrun verify badges.md --binding binding.json {option} --report {mode}.json")
        shown = tape.run(f"jq '{fields}' {mode}.json", hold=3600)
        data = json.loads((work / f"{mode}.json").read_text())
        if json.loads(shown)["elapsed_ms"] != data["durations_ms"]["total"]:
            raise ValueError(f"{mode} timing differs from the session report")
        counts = data["cold_calls"], data["warm_calls"], data["worker_starts"]
        if counts != ((8, 0, 0) if mode == "cold" else (0, 8, 1)) or data["cleanup"]["outcome"] != "clean":
            raise ValueError(counts)
    tape.scene("03   Eight replays per mode   /   64 queries each")
    tape.run("python3 compare.py", timeout=180)
    return tape


def check_warm_capture(fresh, saved):
    # Compare every frame, allowing only the report timings and benchmark values to vary.
    def comparable(path):
        frames = [json.loads(line) for line in path.read_bytes().splitlines()]
        report_times = 0
        for frame in frames[1:-1]:
            frame[2], matches = re.subn(r'(?<="elapsed_ms": )[0-9]+(?=\r\n)', "<ms>", frame[2])
            report_times += matches
        if report_times != 2:
            raise ValueError(f"{path.name} must show both session durations")
        output = frames[-1][2]
        layout, times = re.subn(r" +[0-9]+\.[0-9]{3} s", " <seconds>", output)
        layout, ratios = re.subn(r"[0-9]+\.[0-9]x\r\n\Z", "<ratio>", layout)
        if (times, ratios) != (20, 1):
            raise ValueError(f"{path.name} is missing the paired timings or speedup")
        frames[-1][2] = layout
        return frames

    if comparable(fresh) != comparable(saved):
        raise SystemExit("warm.cast differs beyond the measured timings")


def render(cast, gif):
    subprocess.run(["agg", "--quiet", "--font-family", "Menlo", "--font-size", "18",
                    "--line-height", "1.35", "--theme", "github-dark",
                    "--last-frame-duration", "8" if cast.stem == "warm" else "5",
                    str(cast), str(gif)], check=True)
    if gif.stat().st_size > 160 * 1024:
        raise ValueError(f"{gif.name} exceeds 160 KiB")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--update", action="store_true", help="replace reviewed casts and GIFs")
    parser.add_argument("--render-only", action="store_true", help="check the GIFs from saved casts only")
    args = parser.parse_args()
    if args.render_only and args.update:
        parser.error("--render-only checks the saved GIFs without updating")
    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp).resolve()
        work = stage / "demo"
        if not args.render_only:
            os.environ.pop("SHOWBOAT_REMOTE_URL", None)
            os.environ["PATH"] = str(Path(sys.executable).parent) + os.pathsep + os.environ["PATH"]
            subprocess.run([sys.executable, str(ROOT / "examples/warm-sqlite-utils/prepare.py"),
                            "--output", str(work)], check=True, stdout=subprocess.DEVNULL)
        for record in (badges, reminders, warm):
            cast = stage / f"{record.__name__}.cast"
            gif = cast.with_suffix(".gif")
            if args.render_only:
                shutil.copyfile(DEMOS / cast.name, cast)
            else:
                record(work).save(cast)
                if record is warm and not args.update:
                    check_warm_capture(cast, DEMOS / cast.name)
                    # Check GIF bytes against the original sample, including its timings.
                    shutil.copyfile(DEMOS / cast.name, cast)
            render(cast, gif)
            print(gif.name, gif.stat().st_size, "bytes")
            if not args.update:
                for path in (cast, gif):
                    if path.read_bytes() != (DEMOS / path.name).read_bytes():
                        raise SystemExit(f"{path.name} differs from the checked-in demo")
        if args.update:
            for path in [*stage.glob("*.gif"), *stage.glob("*.cast")]:
                shutil.copyfile(path, DEMOS / path.name)


if __name__ == "__main__":
    main()
