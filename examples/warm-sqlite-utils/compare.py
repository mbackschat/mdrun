"""Time eight independent badge walkthroughs per route in the prepared directory."""

import json
from pathlib import Path
from statistics import median
import subprocess
import tempfile


def replay(mode):
    flags = ["--mode", "cold"] if mode == "cold" else ["--require-warm"]
    with tempfile.TemporaryDirectory() as tmp:
        report = Path(tmp) / "session.json"
        subprocess.run(["mdrun", "verify", "badges.md", "--binding", "binding.json",
                        *flags, "--report", report], check=True, timeout=60)
        data = json.loads(report.read_bytes())
    counts = data["cold_calls"], data["warm_calls"], data["worker_starts"]
    statuses = [(s["route"], s["exit_code"], s["signal"]) for s in data["application_statuses"]]
    if (data["outcome"] != "success" or data["cleanup"]["outcome"] != "clean"
            or counts != ((8, 0, 0) if mode == "cold" else (0, 8, 1))
            or statuses != [(mode, 0, None)] * 8):
        raise ValueError(f"Unexpected {mode} session: {counts}, {statuses}")
    total = data["durations_ms"]["total"]
    if type(total) is not int or total <= 0:
        raise ValueError(f"Expected a positive session duration in milliseconds, got {total!r}")
    return total


def measure(run):
    def row(label, cold, warm):
        return f"{label:<12}{cold / 1000:8.3f} s   {warm / 1000:8.3f} s"

    lines = ["Run   First       Cold         Warm"]
    cold, warm = [], []
    for index in range(8):
        order = ("warm", "cold") if index % 2 else ("cold", "warm")
        pair = {mode: run(mode) for mode in order}
        cold.append(pair["cold"])
        warm.append(pair["warm"])
        lines.append(row(f"{index + 1:>3}   {order[0]}", cold[-1], warm[-1]))
    lines.extend(["", row("Median", median(cold), median(warm)),
                  row("Total", sum(cold), sum(warm)),
                  f"Total speedup: {sum(cold) / sum(warm):.1f}x"])
    return "\n".join(lines)


if __name__ == "__main__":
    print(measure(replay))
