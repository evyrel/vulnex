"""Collect unsigned desktop candidates only after all expected formats exist."""

import hashlib
import json
import os
from pathlib import Path
import re
import platform as host
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
FORMATS = {
    "linux-x64": ("deb", "AppImage"),
    "windows-x64": ("msi", "exe"),
    "macos-x64": ("dmg",),
    "macos-arm64": ("dmg",),
}


def collect(folder, platform, version):
    if not re.fullmatch(r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}", version):
        raise ValueError("Expected a numeric major.minor.patch version")
    files = []
    for suffix in FORMATS[platform]:
        matches = [p for p in folder.glob(f"*/*.{suffix}")
                   if p.is_file() and not p.is_symlink() and re.search(rf"(?<![0-9.]){re.escape(version)}(?![0-9]|[.][0-9])",p.name)]
        if len(matches) != 1 or matches[0].stat().st_size == 0:
            raise ValueError(f"Expected one nonempty {suffix} for {version}")
        files.append(matches[0])
    return files


def digest(path):
    checksum = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            checksum.update(chunk)
    return checksum.hexdigest()


def main(platform):
    machine = host.machine().lower()
    arch = {"x86_64":"x64", "amd64":"x64", "arm64":"arm64", "aarch64":"arm64"}[machine]
    system = {"darwin":"macos","linux":"linux","win32":"windows"}[sys.platform]
    if f"{system}-{arch}" != platform:
        raise ValueError("Runner does not match the requested target")
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], cwd=ROOT
    ))
    version = json.loads((ROOT / "package.json").read_text())["version"]
    if {p["version"] for p in metadata["packages"]} != {version}:
        raise ValueError("Workspace versions differ")
    artifacts = collect(ROOT / "target/release/bundle", platform, version)
    out = ROOT / "candidates"
    out.mkdir()
    for item in artifacts:
        shutil.copy2(item, out / f"vulnex-{version}-{platform}-unsigned{item.suffix}")
    for item in ("LICENSE", "NOTICE", "THIRD-PARTY-NOTICES.txt", "CHANGELOG.md",
                 "docs/dependencies.tsv", "docs/licensing.md"):
        shutil.copy2(ROOT / item, out)
    (out / "candidate.txt").write_text(
        f"VULNEX {version} · {platform} · unsigned\n"
        f"commit {os.environ['GITHUB_SHA']}\n"
        "CI built and tested the workspace. Installation and signing are unverified.\n"
        "For internal validation only. Review distribution terms before release.\n",
        encoding="utf-8",
    )
    lines = [f"{digest(path)}  {path.name}\n" for path in sorted(out.iterdir())]
    (out / "sha256sums.txt").write_bytes("".join(lines).encode())


if __name__ == "__main__":
    main(sys.argv[1])
