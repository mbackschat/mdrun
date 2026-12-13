"""Serve only the demo's small, synchronous sqlite-utils table queries."""

import argparse
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
import sqlite3
import sys

import click
from sqlite_utils import hookimpl
from sqlite_utils.cli import cli
from sqlite_utils.plugins import pm

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mdrun_sdk import Application, Eligible, Invocation, Refused, run_worker
from queries import QUERIES


class Badges(Application):
    def __init__(self):
        self.streams = sys.stdout, sys.stderr
        self.connections: list[sqlite3.Connection] = []
        pm.register(self)

    @hookimpl
    def prepare_connection(self, conn: sqlite3.Connection) -> None:
        self.connections.append(conn)

    def classify(self, argv: tuple[str, ...]) -> Eligible | Refused:
        return Eligible() if argv in QUERIES else Refused("unsupported_query")

    def invoke(self, request: Invocation) -> int:
        output, errors = StringIO(), StringIO()
        # Only these synchronous commands run in the dedicated worker. Click and
        # sqlite-utils use process streams, so capture them for this call alone.
        with redirect_stdout(output), redirect_stderr(errors):
            try:
                status = cli.main(args=list(request.argv), prog_name="sqlite-utils", standalone_mode=False)
            except click.ClickException as error:
                error.show(file=errors)
                status = error.exit_code
        request.stdout.write(output.getvalue().encode())
        request.stderr.write(errors.getvalue().encode())
        return 0 if status is None else status

    def close_connections(self) -> None:
        # sqlite_utils.utils._close_databases in 4.3 suppresses sqlite3.Error.
        # close() is idempotent and any remaining failure must prevent reuse.
        for connection in self.connections:
            connection.close()
        self.connections.clear()

    def reset(self, request: Invocation) -> None:
        self.close_connections()
        if self.streams != (sys.stdout, sys.stderr) or click.get_current_context(silent=True) is not None:
            raise RuntimeError("CLI context leaked across calls")

    def close(self) -> None:
        pm.unregister(self)
        self.close_connections()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("config", type=Path)
    args = parser.parse_args()
    try:
        run_worker(args.config, Badges)
    except BaseException:
        raise SystemExit(70)
