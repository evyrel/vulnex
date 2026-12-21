"""Inventory the locked workspace including optional and foreign-target packages."""

import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def inventory():
    cargo = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked"], cwd=ROOT
    ))
    for item in cargo["packages"]:
        if item["source"] is None:
            continue
        if item["source"] != "registry+https://github.com/rust-lang/crates.io-index":
            raise ValueError(f"Review non-registry source for {item['name']}")
        name, version = item["name"], item["version"]
        yield ("cargo", name, version, item["license"],
               f"https://crates.io/api/v1/crates/{name}/{version}/download")

    packages = json.loads((ROOT / "package-lock.json").read_text())["packages"]
    for path, item in packages.items():
        if not path:
            continue
        name = path.rsplit("node_modules/", 1)[-1]
        if not item["resolved"].startswith("https://registry.npmjs.org/"):
            raise ValueError(f"Review non-registry source for {name}")
        yield ("npm", name, item["version"], item["license"], item["resolved"])


def main():
    lines = ["registry\tname\tversion\tdeclared license\tsource archive"]
    for row in sorted(inventory()):
        if not all(row) or any("\t" in value or "\n" in value for value in row):
            raise ValueError(f"Review metadata for {row[1]}")
        lines.append("\t".join(row))
    target = ROOT / "docs" / "dependencies.tsv"
    data = "\n".join(lines) + "\n"
    if sys.argv[1:] == ["--check"]:
        if target.read_text() != data:
            raise SystemExit("Review updated dependencies and refresh docs/dependencies.tsv")
    elif sys.argv[1:]:
        raise SystemExit("usage: python3 tools/licenses.py [--check]")
    else:
        target.write_text(data)


if __name__ == "__main__":
    main()
