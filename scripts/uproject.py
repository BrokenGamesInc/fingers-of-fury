#!/usr/bin/env python3
# usage: scripts/uproject.py add-module <Module> <Runtime|Editor> (adds it to the .uproject in the repo root)
import copy
import json
import sys
from pathlib import Path
from typing import Any

type Project = dict[str, Any]
KINDS = ("Runtime", "Editor")


def with_module(project: Project, name: str, kind: str) -> Project:
    modules: list[dict[str, str]] = project.get("Modules", [])
    if any(module.get("Name") == name for module in modules):
        message = f"{name} is already a module of the project"
        raise ValueError(message)
    added = copy.deepcopy(project)
    added["Modules"] = [*modules, {"Name": name, "Type": kind, "LoadingPhase": "Default"}]
    return added


def main(args: list[str]) -> None:
    if len(args) != len(("add-module", "name", "kind")) or args[0] != "add-module" or args[2] not in KINDS:
        sys.exit("usage: scripts/uproject.py add-module <Module> <Runtime|Editor>")
    found = sorted(Path().glob("*.uproject"))
    if len(found) != 1:
        sys.exit(f"want one .uproject in the repo root, found {len(found)}")
    project: Project = json.loads(found[0].read_text(encoding="utf-8-sig"))
    try:
        updated = with_module(project, args[1], args[2])
    except ValueError as error:
        sys.exit(str(error))
    found[0].write_text(json.dumps(updated, indent="\t") + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main(sys.argv[1:])
