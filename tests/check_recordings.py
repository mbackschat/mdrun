"""Replay only reviewed recordings. Check their answers independently of replay."""
import argparse
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
from threading import Thread

EXAMPLES = Path(__file__).resolve().parents[1] / "docs/examples"
LOCAL = {
    "greeting.md": ["hello from mdrun"],
    "grep.md": ["2:ERROR timeout\n3:error retry"],
    "basename.md": ["sales"],
    "reminders.md": ["85", "alice@example.org\nmartin@example.org"],
    "investigation.md": [
        "SELECT email, sum(amount) AS due\nFROM invoices\nWHERE paid = 0\nGROUP BY email\nORDER BY email;",
        '{"rows":1,"total":85}',
        '{"rows":2,"total":85}',
        "alice@example.org\t███████████\t55\nmartin@example.org\t██████\t30",
    ],
    "orders/api.md": [
        '{"id":42,"status":"Ready for pickup","items":["Desk lamp","USB cable"]}\nHTTP 200',
        "HTTP 404",
    ],
}
BROWSER = {"orders/browser.md": [
    "Pickup desk", "Element visible", "Ready for pickup", "false", "Clicked", "Desk lamp\nUSB cable",
]}


def check_answers(path, expected):
    recording = path.read_text(encoding="utf-8")
    outputs = re.findall(r"^```output\n(.*?)\n```$", recording, re.M | re.S)
    if outputs != expected:
        raise ValueError(f"{path}: expected {expected!r}, recorded {outputs!r}")


def check_screenshots():
    path = EXAMPLES / "orders/browser.md"
    images = re.findall(r"^```\n\n!\[.*?\]\(([^)]+)\)$", path.read_text(), re.M)
    if len(set(images)) != 2 or len(images) != 2:
        raise ValueError("expected separate closed and open screenshots")
    readme = (EXAMPLES.parents[1] / "README.md").read_text()
    if f"](docs/examples/orders/{images[1]})" not in readme:
        raise ValueError("the README should show the expanded packing list")
    for image in images:
        data = (path.parent / image).read_bytes()
        if not data.startswith(b"\x89PNG\r\n\x1a\n") or not data.endswith(b"IEND\xaeB\x60\x82"):
            raise ValueError(f"missing PNG signature or end: {image}")


def replay(binary, browser, scratch):
    env = dict(os.environ, RODNEY_HOME=scratch)
    env.pop("SHOWBOAT_REMOTE_URL", None)

    def run(*args):
        subprocess.run(args, cwd=scratch, env=env, check=True, timeout=120)

    if browser:
        run("rodney", "start")
    try:
        for name, answers in (BROWSER if browser else LOCAL).items():
            print(f"Checking {name}", flush=True)
            check_answers(EXAMPLES / name, answers)
            run(binary, "--workdir", scratch if browser else EXAMPLES, "verify", EXAMPLES / name)
    finally:
        if browser:
            run("rodney", "stop")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mdrun", type=Path, required=True)
    parser.add_argument("--browser", action="store_true")
    args = parser.parse_args()
    check_screenshots()
    handler = partial(SimpleHTTPRequestHandler, directory=EXAMPLES / "orders/site")
    with TemporaryDirectory() as scratch, ThreadingHTTPServer(("127.0.0.1", 8765), handler) as server:
        thread = Thread(target=server.serve_forever)
        thread.start()
        try:
            replay(args.mdrun.resolve(strict=True), args.browser, scratch)
        finally:
            server.shutdown()
            thread.join()


if __name__ == "__main__":
    main()
