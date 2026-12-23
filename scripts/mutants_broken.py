#!/usr/bin/env python3
from __future__ import annotations

import json
import pathlib
import re
import sys

FULL = re.compile(r"No space left on device|not enough space on the disk|os error 112\b")
STOPPED = re.compile(r"(?:could not compile|failed to run custom build command for) `([^` ]+)")
COLOUR = re.compile(r"\x1b\[[0-9;]*m")
OURS = "cp-"


def why(summary: str, log: str) -> str | None:
    if FULL.search(log):
        return "the disk was full"
    if summary != "Unviable":
        return None
    # a mutant only touches the workspace, so a build that stops anywhere else is not its doing
    stopped = STOPPED.findall(log)
    foreign = [name for name in stopped if not name.startswith(OURS)]
    if foreign:
        return f"{foreign[0]} did not compile"
    return None if stopped else "its build stopped before reaching it"


def broken(report: pathlib.Path) -> list[str]:
    found = []
    for one in json.loads(report.read_text(encoding="utf-8")).get("outcomes") or []:
        scenario = one["scenario"]
        name = scenario if isinstance(scenario, str) else scenario["Mutant"]["name"]
        at = report.parent / "log" / re.split(r"[\\/]", one["log_path"])[-1]
        try:
            log = COLOUR.sub("", at.read_text(encoding="utf-8", errors="replace"))
        except OSError:
            found.append(f"{name}: its log is missing")
            continue
        said = why(one["summary"], log)
        if said:
            found.append(f"{name}: {said}")
    return found


def main() -> int:
    report = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "mutants.out") / "outcomes.json"
    try:
        found = broken(report)
    except (OSError, ValueError, KeyError, TypeError) as wrong:
        print(f"::error::{report} cannot be read: {wrong!r}")
        return 1
    if found:
        print(f"::error::{len(found)} mutants were never measured, the first one: {found[0]}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
