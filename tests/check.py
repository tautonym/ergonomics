"""Run the example programs, independent consumers and compiler diagnostics."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
TESTS = ROOT / "tests"


def cargo(command, *args, fixture=None, **kwargs):
    manifest = ["--manifest-path", TESTS / fixture / "Cargo.toml"] if fixture else []
    return subprocess.run(["cargo", command, "--locked", *manifest, *args],
                          cwd=ROOT, check=True, **kwargs)


def check_sources():
    for base in [ROOT / "crates", TESTS]:
        for directory, folders, files in os.walk(base):
            folders[:] = [d for d in folders if d != "target"]
            for name in files:
                path = Path(directory) / name
                if path.suffix == ".rs" and len(path.read_bytes().splitlines()) >= 300:
                    raise SystemExit(f"{path} must stay below 300 lines")
    for manifest in (TESTS / "upstream").glob("*/provenance.json"):
        record = json.loads(manifest.read_text(encoding="utf-8"))
        for item in record["files"]:
            path = manifest.parent / item["path"]
            if hashlib.sha256(path.read_bytes()).hexdigest() != item["sha256"]:
                raise SystemExit(f"Pinned source or notice changed: {path}")


def examples():
    build = cargo("build", "--workspace", "--examples", "--message-format=json-render-diagnostics",
                  encoding="utf-8", stdout=subprocess.PIPE)
    for line in build.stdout.splitlines():
        item = json.loads(line)
        if item.get("executable") and "example" in item["target"]["kind"]:
            subprocess.run([item["executable"]], cwd=ROOT, check=True)


def consumers():
    for name in ("edition-2024", "no-std", "renamed-dependency", "builder-hygiene"):
        cargo("test", "--workspace", fixture=name)

    for features in ("", "compression", "telemetry", "compression,telemetry"):
        flags = ["--no-default-features"]
        if features:
            flags += ["--features", features]
        cargo("test", "--all-targets", *flags, fixture="conditional-fields")
        cargo("clippy", "--all-targets", *flags, "--", "-D", "warnings", fixture="conditional-fields")
        cargo("run", "--example", "config", *flags, fixture="conditional-fields")


if __name__ == "__main__":
    os.environ.setdefault("CARGO_TARGET_DIR", str(ROOT / "target"))
    check_sources()
    examples()
    consumers()
    subprocess.run([sys.executable, TESTS / "ui/check.py"], cwd=ROOT, check=True)
