"""Check an assembled or published mdrun formula in a disposable Homebrew installation."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tarfile
import tomllib

if __package__:
    from . import distribution
else:
    import distribution

ROOT = Path(__file__).resolve().parents[1]
FORMULA = "mbackschat/tap/mdrun"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def candidate(assets, version, target):
    checksums = (assets / "SHA256SUMS").read_text()
    rendered = distribution.formula(version, checksums)
    if (assets / "mdrun.rb").read_bytes() != rendered.encode():
        raise ValueError("formula differs from the checked template and digests")
    archive = assets / f"mdrun-v{version}-{target}.tar.gz"
    if [digest(archive), archive.name] not in [line.split() for line in checksums.splitlines()]:
        raise ValueError(f"archive checksum mismatch: {archive.name}")
    return archive


def verify_install(prefix, assets, target, archive):
    record = json.loads((assets / f"mdrun-build-{target}.json").read_text())
    executable = prefix / "bin/mdrun"
    if record["target"] != target or not executable.is_symlink() or digest(executable) != record["binary_sha256"]:
        raise ValueError("installed binary differs from native build record")
    base = archive.name.removesuffix(".tar.gz")
    with tarfile.open(archive, "r:gz") as package:
        for name in ("LICENSE", "THIRD_PARTY_NOTICES.txt", "TOOLCHAIN_NOTICES.txt"):
            if (prefix / "opt/mdrun" / name).read_bytes() != package.extractfile(f"{base}/{name}").read():
                raise ValueError(f"installed notice differs: {name}")
        for page in (ROOT / "docs/man").glob("*.1"):
            name = f"share/man/man1/{page.name}"
            linked = prefix / name
            if not linked.is_symlink() or linked.read_bytes() != package.extractfile(f"{base}/{name}").read():
                raise ValueError(f"missing or incorrect linked manual: {name}")


def brew_path(*args):
    return Path(subprocess.check_output(["brew", *args], text=True).strip())


def brew(*args):
    subprocess.run(["brew", *args, FORMULA], check=True)


def qualify(assets, public):
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    target = {("Darwin", "arm64"): "aarch64-apple-darwin",
              ("Linux", "aarch64"): "aarch64-unknown-linux-musl",
              ("Linux", "x86_64"): "x86_64-unknown-linux-musl"}[platform.system(), platform.machine()]
    archive = candidate(assets, version, target)
    os.environ.update(HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_NO_ANALYTICS="1",
                      HOMEBREW_NO_INSTALL_CLEANUP="1", HOMEBREW_NO_AUTOREMOVE="1")
    prefix = brew_path("--prefix")
    executable = prefix / "bin/mdrun"
    if os.path.lexists(executable) or (brew_path("--cellar") / "mdrun").exists():
        raise ValueError("requires a disposable prefix without an existing mdrun installation")
    tap = brew_path("--repository") / "Library/Taps/mbackschat/homebrew-tap"
    tap.mkdir(parents=True, exist_ok=False)
    try:
        subprocess.run(["git", "init", "-q", str(tap)], check=True)
        subprocess.run(["git", "-C", str(tap), "remote", "add", "origin",
                        "https://github.com/mbackschat/homebrew-tap"], check=True)
        (tap / "Formula").mkdir()
        shutil.copyfile(assets / "mdrun.rb", tap / "Formula/mdrun.rb")
        brew("trust", "--formula")
        brew("audit", "--strict")
        cache = brew_path("--cache", "--formula", FORMULA)
        if not cache.name.endswith(archive.name):
            raise ValueError(f"unexpected Homebrew archive: {cache}")
        if public:
            brew("fetch", "--force", "--formula")
        else:
            cache.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(archive, cache)
        if digest(cache) != digest(archive):
            raise ValueError("Homebrew download differs from assembled archive")
        brew("install")
        try:
            brew("test")
            verify_install(prefix, assets, target, archive)
        finally:
            brew("uninstall")
        links = [executable, *(prefix / "share/man/man1" / p.name for p in (ROOT / "docs/man").glob("*.1"))]
        if any(os.path.lexists(path) for path in links):
            raise ValueError("Homebrew left executable or manual links after uninstall")
    finally:
        shutil.rmtree(tap)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("assets", type=Path)
    parser.add_argument("--public", action="store_true", help="fetch the published archive through Homebrew")
    args = parser.parse_args()
    qualify(args.assets, args.public)
