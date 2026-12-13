"""Guard publication against bypassing qualification of the tagged source."""

from pathlib import Path
import re
import unittest


ROOT = Path(__file__).resolve().parents[1]


class ReleaseGateTests(unittest.TestCase):
    def test_release_builds_do_not_repeat_source_checks(self):
        release = (ROOT / ".github/workflows/release.yml").read_text()
        build = release.split("\n  build:\n")[1].split("\n  sdk:\n")[0]
        for duplicate in ("cargo fmt", "cargo clippy", "cargo test", "unittest discover -s packaging"):
            self.assertNotIn(duplicate, build)
        self.assertIn("scripts/dependency_policy.py", build)
        self.assertIn("packaging/toolchain.py generate", build)
        self.assertIn("packaging/linux/verify-packages.sh", build)
        qualification = release.split("\n  qualification:\n")[1].split("\n  build:\n")[0]
        self.assertIn("if: github.event_name == 'push' ||", qualification)
        self.assertIn("github.event_name == 'workflow_dispatch' && github.ref != 'refs/heads/main'", qualification)
        self.assertIn("uses: ./.github/workflows/qualification.yml", (ROOT / ".github/workflows/ci.yml").read_text())

    def test_homebrew_checks_candidates_and_public_assets_on_every_target(self):
        release = (ROOT / ".github/workflows/release.yml").read_text()
        self.assertIn("\n  homebrew:\n", release)
        brew = release.split("\n  homebrew:\n", 1)[1]
        for value in ("needs: [assemble, publish]", "needs.publish.result == 'success'",
                      "needs.assemble.result == 'success'", "packaging/verify_homebrew.py",
                      "--public", "macos-15", "ubuntu-24.04", "ubuntu-24.04-arm"):
            self.assertIn(value, brew)
        self.assertNotIn("contents: write", brew)

    def test_source_checks_keep_timing_and_handoff_guards_isolated(self):
        workflow = (ROOT / ".github/workflows/qualification.yml").read_text()
        for value in ("ports::", "verify_many::publication_", "session::custody::tests::",
                      "--test-threads=1", "--skip", "cargo test --locked"):
            self.assertIn(value, workflow)
        self.assertNotIn("needs: check", workflow)
        self.assertIn('--candidate "$PWD/target/release/mdrun"', workflow)

    def test_publication_requires_same_run_qualification(self):
        release = (ROOT / ".github/workflows/release.yml").read_text()
        qualification = re.search(r"^  qualification:\n(.*?)(?=^  \w|\Z)", release, re.M | re.S)
        self.assertIsNotNone(qualification, "release must invoke qualification, not inspect historical CI")
        self.assertIn("uses: ./.github/workflows/qualification.yml", qualification[1])
        publish = release.split("\n  publish:\n", 1)[1].split("\n  homebrew:\n")[0]
        self.assertRegex(publish, r"needs: \[[^\]]*qualification[^\]]*\]")
        self.assertNotIn("always()", publish)
        self.assertNotIn("continue-on-error", release)

    def test_shared_qualification_covers_runtime_and_differential_on_exact_source(self):
        workflow = (ROOT / ".github/workflows/qualification.yml").read_text()
        self.assertIn("workflow_call:", workflow)
        self.assertGreaterEqual(workflow.count("uses: actions/checkout@"), 1)
        self.assertEqual(workflow.count("uses: actions/checkout@"), workflow.count("ref: ${{ github.sha }}"))
        for control in ("session::broker::tests::", "session::batch::", "session::python::", "session::jvm_", "warm_owner_loss::", "tests/compatibility/oracle.py", "tests/runtime/session/streaming.py"):
            self.assertIn(control, workflow)
        self.assertNotIn("continue-on-error", workflow)
        for platform in ("macos-15", "ubuntu-24.04", "ubuntu-24.04-arm"):
            self.assertIn(platform, workflow)


if __name__ == "__main__":
    unittest.main()
