"""Check each UI target against its own compiler or Clippy diagnostics."""

import json
import os
from collections import defaultdict
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent


def inventory():
    failures = json.loads((HERE / "cases.json").read_text(encoding="utf-8"))["cases"]
    passing = json.loads((HERE / "passing.json").read_text(encoding="utf-8"))["cases"]
    names = [case["bin"] for case in failures] + passing
    sources = {path.stem for path in (HERE / "src/bin").glob("*.rs")}
    if set(names) != sources or len(names) != len(sources):
        raise ValueError(f"Duplicate or unlisted UI targets. Check these names: {set(names) ^ sources}")
    for case in failures:
        groups = [[s] for s in case.get("contains", [])] + case.get("contains_any", [])
        if not groups or any(not group or not all(s.strip() for s in group) for group in groups):
            raise ValueError(f"Empty diagnostic expectation for {case['bin']}")
        if case.get("tool", "check") not in ("check", "clippy"):
            raise ValueError(f"Unknown tool for {case['bin']}")
    return failures, set(passing)


def check(tool, cases, passing):
    # Keep one Cargo graph per tool. A separate rustc invocation still checks each bin.
    command = ["cargo", tool, "--locked", "--keep-going", "--message-format=json"]
    if tool == "check":
        command.append("--bins")
    else:
        for case in cases:
            command.extend(["--bin", case["bin"]])
        command.extend(["--", "-D", "warnings"])
    result = subprocess.run(command, cwd=HERE, capture_output=True, encoding="utf-8",
                            env={**os.environ, "CARGO_TERM_COLOR": "never"})
    errors = defaultdict(list)
    built = set()
    finished = False
    for line in result.stdout.splitlines():
        item = json.loads(line)
        if item["reason"] == "build-finished":
            finished = True
        if item.get("target", {}).get("kind") != ["bin"]:
            continue
        name = item["target"]["name"]
        if item["reason"] == "compiler-artifact":
            built.add(name)
        if item["reason"] == "compiler-message" and item["message"]["level"] == "error":
            errors[name].append(item["message"]["rendered"])

    if not finished or result.returncode != 101 or "internal compiler error" in result.stderr:
        raise SystemExit(result.stderr[-4000:] or f"Unexpected Cargo status {result.returncode}")
    problems = []
    for name in sorted(passing - built):
        problems.append(f"{name} should compile\n{''.join(errors[name])}")
    for case in cases:
        name = case["bin"]
        output = "".join(errors[name])
        missing = [s for s in case.get("contains", []) if s not in output]
        missing.extend(group for group in case.get("contains_any", [])
                       if not any(s in output for s in group))
        if name in built or not output or missing:
            problems.append(f"{name}: missing {missing}\n{output}")
    if problems:
        raise SystemExit("\n".join(problems))
    print(f"{tool}: {len(cases)} expected rejections, {len(passing)} successful builds")


if __name__ == "__main__":
    failures, passing = inventory()
    lint = [case for case in failures if case.get("tool") == "clippy"]
    check("check", [case for case in failures if case.get("tool", "check") == "check"],
          passing | {case["bin"] for case in lint})
    check("clippy", lint, set())
