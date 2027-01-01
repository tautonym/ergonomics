#!/usr/bin/env python3
"""Install the reviewed zrail release binary after verifying its pinned archive hash."""

import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import tarfile
import urllib.request
import zipfile


ROOT = Path(__file__).resolve().parents[1]
PINS = ROOT / "zrail/toolchain.json"
MAX_ARCHIVE_BYTES = 64 * 1024 * 1024


def host_target():
    machine = platform.machine().lower()
    architecture = {"amd64": "x86_64", "x86_64": "x86_64",
                    "arm64": "aarch64", "aarch64": "aarch64"}.get(machine)
    suffix = {"Linux": "unknown-linux-gnu", "Darwin": "apple-darwin",
              "Windows": "pc-windows-msvc"}.get(platform.system())
    if not architecture or not suffix:
        raise ValueError("No reviewed prebuilt zrail target for this host; use --target or the documented Cargo install.")
    return architecture + "-" + suffix


def unpack(data, filename, binary_name):
    if filename.endswith(".zip"):
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            names = archive.namelist()
            if len(names) != len(set(names)) or set(names) != {binary_name, "LICENSE", "README.md"}:
                raise ValueError("Unexpected release ZIP contents")
            return {name: archive.read(name) for name in names}
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
        members = archive.getmembers()
        names = [member.name for member in members]
        if (len(names) != len(set(names)) or set(names) != {binary_name, "LICENSE", "README.md"}
                or not all(member.isfile() for member in members)):
            raise ValueError("Unexpected release tar contents")
        return {member.name: archive.extractfile(member).read() for member in members}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", type=Path, default=ROOT / "target/zrail")
    parser.add_argument("--target", help="Explicit reviewed release target; defaults to the current host")
    args = parser.parse_args()
    pins = json.loads(PINS.read_text(encoding="utf-8"))
    target = args.target or host_target()
    if target not in pins["artifacts"]:
        raise ValueError("No reviewed archive for target " + target)
    selected = pins["artifacts"][target]
    with urllib.request.urlopen(selected["url"], timeout=60) as response:
        data = response.read(MAX_ARCHIVE_BYTES + 1)
    if len(data) > MAX_ARCHIVE_BYTES:
        raise ValueError("Release archive exceeds the download limit")
    digest = hashlib.sha256(data).hexdigest()
    if digest != selected["sha256"]:
        raise ValueError("Release archive does not match the reviewed SHA-256")
    binary_name = "zrail.exe" if target.endswith("windows-msvc") else "zrail"
    contents = unpack(data, selected["filename"], binary_name)
    directory = args.directory.resolve()
    directory.mkdir(parents=True, exist_ok=True)
    for name, content in contents.items():
        path = directory / name
        if path.is_symlink() or (path.exists() and path.read_bytes() != content):
            raise ValueError("Refusing to replace a different existing file: " + str(path))
    for name, content in contents.items():
        path = directory / name
        if not path.exists():
            with path.open("xb") as output:
                output.write(content)
        if name == binary_name and os.name != "nt":
            path.chmod(0o755)
    print(json.dumps({"version": pins["version"], "target": target,
                      "binary": str(directory / binary_name),
                      "archive_sha256": digest}, indent=2))


if __name__ == "__main__":
    main()
