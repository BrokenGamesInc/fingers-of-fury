#!/usr/bin/env python3
# usage: scripts/ue_report.py <report-dir> (fails unless the Unreal automation report there ran tests and all passed)
import json
import sys
from pathlib import Path
from typing import Any

type Report = dict[str, Any]
STATES = {"Fail": "failed", "NotRun": "not run"}


def verdict(report: Report) -> list[str]:
    tests: list[dict[str, str]] = report.get("tests", [])
    problems = [f"{STATES[t['state']]}: {t['fullTestPath']}" for t in tests if t.get("state") in STATES]
    passed = int(report.get("succeeded", 0)) + int(report.get("succeededWithWarnings", 0))
    if passed + len(problems) == 0:
        return ["no test ran"]
    return problems


def main(args: list[str]) -> int:
    if len(args) != 1:
        sys.exit("usage: scripts/ue_report.py <report-dir>")
    index = Path(args[0]) / "index.json"
    if not index.exists():
        print(f"{index} is missing: the tests did not finish")
        return 1
    problems = verdict(json.loads(index.read_text(encoding="utf-8-sig")))
    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
