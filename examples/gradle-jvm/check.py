"""Verify the installed CLI, then compare cold and warm runs of the same document."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from zipfile import ZipFile


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def check_distribution(environment):
    distribution = Path("build/install/greet").resolve()
    files = {path.relative_to(distribution).as_posix() for path in distribution.rglob("*") if path.is_file()}
    require(files == {"bin/greet", "bin/greet.bat", "lib/greet.jar"}, f"Unexpected CLI distribution: {files}")
    cli = distribution / "bin/greet"
    jar = distribution / "lib/greet.jar"
    with ZipFile(jar) as archive:
        classes = {name for name in archive.namelist() if name.endswith(".class")}
        require(classes == {"example/Greet.class"}, f"Unexpected CLI classes: {classes}")
    for name, expected in (("Ada", b"Hello, Ada!\n"), ("Lin", b"Hello, Lin!\n")):
        result = subprocess.run([cli, name], capture_output=True, check=True, env=environment)
        require(result.stdout == expected and not result.stderr, f"Unexpected packaged output for {name}")
    return cli, jar


def verify(host):
    environment = {"JAVA_HOME": os.environ["JAVA_HOME"], "PATH": "/usr/bin:/bin",
                   "PWD": str(Path.cwd()), "LC_ALL": "C"}
    cli, jar = check_distribution(environment)
    host = shutil.which(host) or sys.exit(f"Cannot find {host}")
    require(subprocess.check_output([host, "--version"]) == b"mdrun 0.1.0\n", "Use mdrun 0.1.0")
    java = Path(os.environ["JAVA_HOME"]).resolve() / "bin/java"
    sdk = Path("build/sdk").resolve()
    manifest = json.loads((sdk / "build-manifest.json").read_text())
    jars = [jar, Path("build/libs/greet-worker.jar").resolve()]
    jars.extend(sdk / entry["path"] for entry in manifest["classpath"])
    binding = {
        "version": 1,
        "name": "greet",
        "cold_argv": [str(cli)],
        "worker_argv": [str(java), "-cp", os.pathsep.join(map(str, jars)), "example.WorkerMain"],
        # Greet only reads its argument, never the shell's bookkeeping variables.
        "warm_ignore_env": ["SHLVL", "_"],
    }
    hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in [cli, java, *jars]]
    binding["artifact_id"] = "sha256:" + hashlib.sha256(json.dumps([binding, hashes]).encode()).hexdigest()
    Path("build/binding.json").write_text(json.dumps(binding, indent=2) + "\n")
    for route, options, counts in [("cold", ["--mode", "cold"], (2, 0, 0)),
                                   ("warm", ["--require-warm"], (0, 2, 1))]:
        path = Path(f"build/{route}.json")
        subprocess.run([host, "verify", "greetings.md", "--binding", "build/binding.json",
                        "--report", path, *options], check=True, stdin=subprocess.DEVNULL, env=environment)
        report = json.loads(path.read_text())
        require(report["artifact_id"] == binding["artifact_id"], f"Wrong build in {path}")
        require((report["outcome"], report["infrastructure_failure"], report["cleanup"]["outcome"]) ==
                ("success", None, "clean"), f"Session failure in {path}")
        require((report["cold_calls"], report["warm_calls"], report["worker_starts"]) == counts,
                f"Unexpected routes in {path}")
        require([(call["route"], call["exit_code"], call["signal"]) for call in report["application_statuses"]]
                == [(route, 0, None)] * 2, f"Unexpected application statuses in {path}")
        print(f"{route} calls=2 workers={report['worker_starts']} cleanup=clean")


if __name__ == "__main__":
    verify(sys.argv[1])
