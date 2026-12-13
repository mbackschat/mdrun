"""Record eight sqlite-utils queries in a new directory outside the checkout."""

import argparse
from contextlib import closing
import hashlib
from importlib import metadata
import json
import os
from pathlib import Path
import shlex
import shutil
import sqlite3
import subprocess
import sys

from queries import QUERIES


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DEFAULT_MDRUN = shutil.which("mdrun") or ROOT / "target/release/mdrun"


def prepare(output: Path, mdrun: Path) -> None:
    python = Path(sys.executable)  # Resolving the symlink would leave the virtual environment.
    launcher = python.with_name("sqlite-utils")
    if sys.version_info < (3, 12) or sys.prefix == sys.base_prefix or not launcher.is_file():
        raise ValueError("use a Python 3.12+ virtual environment with sqlite-utils installed")
    if metadata.version("sqlite-utils") != "4.3" or metadata.entry_points(group="sqlite_utils"):
        raise ValueError("use sqlite-utils 4.3 without third-party plugins")
    if output.exists() or output.is_symlink() or output.resolve().is_relative_to(ROOT):
        raise ValueError("--output must be a new directory outside the checkout")
    output = output.resolve()
    output.mkdir()
    shutil.copyfile(HERE / "compare.py", output / "compare.py")
    worker = output / "worker"
    (worker / "mdrun_sdk").mkdir(parents=True)
    shutil.copyfile(ROOT / "sdk/python/mdrun_sdk/__init__.py", worker / "mdrun_sdk/__init__.py")
    for name in ("worker.py", "queries.py"):
        shutil.copyfile(HERE / name, worker / name)
    binding = {
        "version": 1,
        "name": "sqlite-utils",
        "worker_argv": [str(python), "-I", "-B", str(worker / "worker.py")],
        "cold_argv": [str(launcher)],
        "warm_ignore_env": ["SHLVL", "_"],
        "context": {"cwd": str(output), "environment": {
            "PWD": str(output), "OLDPWD": None, "LC_ALL": "C", "LANG": "C",
            "PYTHONHOME": None, "PYTHONPATH": None, "_SQLITE_UTILS_COMPLETE": None,
        }},
    }
    identity = hashlib.sha256(json.dumps(binding, sort_keys=True).encode())
    for path in [python, launcher, *sorted(worker.rglob("*.py"))]:
        identity.update(hashlib.sha256(path.read_bytes()).digest())
    for dist in sorted(metadata.distributions(), key=lambda item: item.name):
        identity.update(f"{dist.name}=={dist.version}\n".encode())
        identity.update((dist.read_text("RECORD") or "").encode())
    binding["artifact_id"] = "sha256:" + identity.hexdigest()
    (output / "binding.json").write_text(json.dumps(binding, indent=2) + "\n", encoding="utf-8")

    with closing(sqlite3.connect(output / "event.db")) as db, db:
        db.execute("create table guests (name text, city text, email text)")
        db.executemany("insert into guests values (?, ?, ?)", [
            ("Alice", "Berlin", "alice@example.org"),
            ("Bob", "Paris", "bob@example.org"),
        ])

    env = os.environ.copy()
    env.pop("SHOWBOAT_REMOTE_URL", None)
    env["PATH"] = str(launcher.parent) + os.pathsep + os.environ["PATH"]
    for name, value in binding["context"]["environment"].items():
        if value is None:
            env.pop(name, None)
        else:
            env[name] = value
    subprocess.run([mdrun, "init", "badges.md", "Eight views of the guest list"],
                   cwd=output, env=env, check=True, timeout=30)
    for argv in QUERIES:
        subprocess.run([mdrun, "exec", "badges.md", "sh", shlex.join(["sqlite-utils", *argv])],
                       cwd=output, env=env, check=True, timeout=30)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--mdrun", type=Path, default=DEFAULT_MDRUN)
    args = parser.parse_args()
    try:
        prepare(args.output.expanduser(), args.mdrun.resolve())
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        parser.exit(1, f"Preparation failed: {error}\n")
