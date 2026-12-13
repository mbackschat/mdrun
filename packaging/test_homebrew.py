"""Refuse mismatched input before running Homebrew in the disposable prefix."""

import hashlib
import json
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

if __package__:
    from . import verify_homebrew as brew
else:
    import verify_homebrew as brew


class HomebrewTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.assets = Path(directory.name)
        self.target = "aarch64-apple-darwin"
        checksums = []
        for target in brew.distribution.TARGETS:
            archive = self.assets / f"mdrun-v1.2.3-{target}.tar.gz"
            archive.write_bytes(target.encode())
            checksums.append(f"{hashlib.sha256(archive.read_bytes()).hexdigest()}  {archive.name}\n")
        text = "".join(checksums)
        (self.assets / "SHA256SUMS").write_text(text)
        (self.assets / "mdrun.rb").write_text(brew.distribution.formula("1.2.3", text))

    def test_candidate_archive_and_rendered_formula_must_match(self):
        archive = brew.candidate(self.assets, "1.2.3", self.target)
        original = archive.read_bytes()
        archive.write_bytes(b"corrupt")
        with self.assertRaisesRegex(ValueError, "checksum"):
            brew.candidate(self.assets, "1.2.3", self.target)
        archive.write_bytes(original)
        (self.assets / "mdrun.rb").write_text("wrong formula")
        with self.assertRaisesRegex(ValueError, "formula"):
            brew.candidate(self.assets, "1.2.3", self.target)

    def test_installation_requires_linked_manuals_and_matching_binary(self):
        keg = self.assets / "Cellar/mdrun/1.2.3"
        (keg / "bin").mkdir(parents=True)
        executable = keg / "bin/mdrun"
        executable.write_bytes(b"host")
        (self.assets / "bin").mkdir()
        (self.assets / "bin/mdrun").symlink_to(executable)
        (self.assets / "opt").mkdir()
        (self.assets / "opt/mdrun").symlink_to(keg)
        archive = self.assets / "fixture.tar.gz"
        self.enterContext(patch.object(brew, "ROOT", self.assets))
        manuals = self.assets / "docs/man"
        manuals.mkdir(parents=True)
        (manuals / "mdrun.1").write_text("manual")
        with tarfile.open(archive, "w:gz") as package:
            for name in ("LICENSE", "THIRD_PARTY_NOTICES.txt", "TOOLCHAIN_NOTICES.txt"):
                (keg / name).write_text(name)
                package.add(keg / name, f"fixture/{name}")
            package.add(manuals / "mdrun.1", "fixture/share/man/man1/mdrun.1")
        pages = self.assets / "share/man/man1"
        pages.mkdir(parents=True)
        for page in (brew.ROOT / "docs/man").glob("*.1"):
            (pages / page.name).symlink_to(page)
        record = {"target": self.target, "binary_sha256": hashlib.sha256(b"host").hexdigest()}
        (self.assets / f"mdrun-build-{self.target}.json").write_text(json.dumps(record))
        brew.verify_install(self.assets, self.assets, self.target, archive)
        executable.write_bytes(b"different")
        with self.assertRaisesRegex(ValueError, "binary"):
            brew.verify_install(self.assets, self.assets, self.target, archive)
        executable.write_bytes(b"host")
        (pages / "mdrun.1").unlink()
        with self.assertRaisesRegex(ValueError, "mdrun.1"):
            brew.verify_install(self.assets, self.assets, self.target, archive)
