"""Compare the badge recording and a changed database through both launchers."""

import argparse
from contextlib import closing
import json
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

from prepare import DEFAULT_MDRUN, HERE, ROOT
from queries import QUERIES

sys.path.insert(0, str(ROOT / "sdk/python"))
from worker import Badges, Refused, pm

MDRUN = Path(DEFAULT_MDRUN).resolve()

BADGES = b"name    city\n------  ------\nAlice   Berlin\nBob     Paris\n"
EXPECTED = [
    b"name    city    email\n------  ------  -----------------\n"
    b"Alice   Berlin  alice@example.org\nBob     Paris   bob@example.org\n",
    BADGES,
    b"city    name\n------  ------\nBerlin  Alice\nParis   Bob\n",
    b"name\n------\nBob\nAlice\n",
    b"name    email\n------  -----------------\nAlice   alice@example.org\nBob     bob@example.org\n",
    b"email\n-----------------\nalice@example.org\nbob@example.org\n",
    BADGES.removesuffix(b"Bob     Paris\n"),
    BADGES.replace(b"Alice   Berlin\n", b""),
]


class BadgeDemo(unittest.TestCase):
    def test_only_exact_commands_are_eligible(self):
        self.assertEqual(len(set(QUERIES)), 8)
        with closing(Badges()) as app:
            for args in (("query", "event.db", "select 1"),
                         ("rows", "other.db", "guests", "--table"),
                         (*QUERIES[0], "--load-extension", "unknown")):
                self.assertIsInstance(app.classify(args), Refused)

    def test_cleanup_failure_prevents_reuse(self):
        with closing(Badges()) as app:
            conn = Mock(spec=sqlite3.Connection)
            pm.hook.prepare_connection(conn=conn)
            conn.close.side_effect = [sqlite3.Error(), None]
            with self.assertRaises(sqlite3.Error):
                app.reset(None)
            with patch("sys.stdout"), self.assertRaises(RuntimeError):
                app.reset(None)

    def run_command(self, *args):
        run = subprocess.run(args, cwd=self.work, stdin=subprocess.DEVNULL,
                             capture_output=True, timeout=60)
        self.assertEqual(run.returncode, 0, (args, run.stdout, run.stderr))
        return run

    def check_run(self, mode, command, statuses, *payload):
        flags = ["--mode", "cold"] if mode == "cold" else ["--require-warm"]
        report = self.work / f"{command}-{mode}.json"
        result = self.run_command(MDRUN, command, "--binding", "binding.json",
                                  *flags, "--report", report, *payload)
        data = json.loads(report.read_bytes())
        self.assertEqual(data["version"], 1)
        self.assertEqual(data["artifact_id"], self.artifact)
        self.assertEqual(data["outcome"], "success")
        self.assertIsNone(data["infrastructure_failure"])
        self.assertEqual(data["cleanup"]["outcome"], "clean")
        self.assertEqual(data["author_status"], {"exit_code": 0, "signal": None})
        calls = len(statuses)
        self.assertEqual((data["warm_calls"], data["cold_calls"], data["worker_starts"]),
                         (calls, 0, 1) if mode == "warm" else (0, calls, 0))
        self.assertEqual(data["cold_reasons"], {} if mode == "warm" else {"explicit_cold": calls})
        self.assertEqual([(s["route"], s["exit_code"], s["signal"]) for s in data["application_statuses"]],
                         [(mode, code, None) for code in statuses])
        return result

    def test_badges(self):
        with tempfile.TemporaryDirectory() as parent:
            self.work = Path(parent).resolve()
            demo = self.work / "demo"
            self.run_command(sys.executable, "-B", HERE / "prepare.py", "--output", demo, "--mdrun", MDRUN)
            self.work = demo
            self.artifact = json.loads((demo / "binding.json").read_bytes())["artifact_id"]
            document = (demo / "badges.md").read_bytes()
            self.assertEqual(re.findall(rb"```output\n(.*?)```", document, re.S), EXPECTED)
            excerpt = (HERE / "README.md").read_bytes().split(b"````markdown\n")[1].split(b"````")[0]
            self.assertIn(excerpt, document)
            database = demo / "event.db"
            original = database.read_bytes()
            for mode in ("cold", "warm"):
                self.check_run(mode, "verify", [0] * len(EXPECTED), "badges.md")
                self.assertEqual(database.read_bytes(), original)
                self.assertEqual(list(demo.glob("event.db-*")), [])

            # Markdown captures combined output. Replay directly as well so
            # stdout, stderr and the two ignored environment names are tested.
            queries = re.findall(rb"```sh\n(.*?)\n```", document)
            script = "".join(f"SHLVL=7 _=test {query.decode()}\n" for query in queries)
            for mode in ("cold", "warm"):
                database.write_bytes(original)
                (demo / "empty.db").touch()
                (demo / "changed.db").write_bytes(original)
                with closing(sqlite3.connect(demo / "changed.db")) as db, db:
                    db.execute("update guests set city='Rome' where name='Bob'")
                statuses = [0] * len(EXPECTED) + [1, 0]
                result = self.check_run(mode, "session", statuses, "--", "sh", "-ec", script + """
                    badges() { sqlite-utils rows event.db guests -c name -c city --table; }
                    mv empty.db event.db
                    badges || test "$?" -eq 1
                    mv changed.db event.db
                    badges
                """)
                self.assertEqual(result.stdout, b"".join(EXPECTED) + BADGES.replace(b"Paris", b"Rome"))
                self.assertEqual(result.stderr, b"Error: no such table: guests\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mdrun", type=Path, default=MDRUN)
    MDRUN = parser.parse_args().mdrun.resolve()
    unittest.main(argv=[sys.argv[0]])
