#!/usr/bin/env python3
# usage: scripts/ps_header.py file... (prints each way a PowerShell script or module falls short of the required header)
import re
import sys
from pathlib import Path

REQUIRES = "#Requires -Version 7.4"
SETTINGS = (
    "Set-StrictMode -Version Latest",
    "$ErrorActionPreference = 'Stop'",
    "$PSNativeCommandUseErrorActionPreference = $true",
)
PARAM = re.compile(r"\[CmdletBinding\([^)]*\)\]\s*param\s*\(", re.IGNORECASE)
OPENERS = {"(": ")", "[": "]", "{": "}"}


def depth_change(char: str) -> int:
    return 1 if char in OPENERS else -1 if char in OPENERS.values() else 0


def scan(text: str, start: int) -> list[tuple[int, int]]:
    depths: list[tuple[int, int]] = []
    depth, quote = 0, ""
    for at in range(start, len(text)):
        char = text[at]
        if quote:
            quote = "" if char == quote else quote
        elif char in "'\"":
            quote = char
        else:
            depth += depth_change(char)
            depths.append((at, depth))
    return depths


def matching(text: str, start: int) -> int:
    return next(at for at, depth in scan(text, start) if depth == 0)


def split_top(text: str) -> list[str]:
    cuts = [at for at, depth in scan(text, 0) if depth == 0 and text[at] == ","]
    bounds = zip([-1, *cuts], [*cuts, len(text)], strict=True)
    return [part for left, right in bounds if (part := text[left + 1 : right].strip())]


def declaration(text: str) -> tuple[str, list[str]]:
    attributes: list[str] = []
    rest = text.lstrip()
    while rest.startswith("["):
        end = matching(rest, 0)
        attributes.append(rest[1:end])
        rest = rest[end + 1 :].lstrip()
    name = re.match(r"\$(\w+)", rest)
    return (name.group(1) if name else rest, attributes)


def parameters(body: str) -> list[tuple[str, list[str]]]:
    return [declaration(part) for part in split_top(body)]


def parameter_problems(name: str, attributes: list[str]) -> list[str]:
    types = [a for a in attributes if "(" not in a]
    found: list[str] = []
    if not types:
        found.append(f"parameter ${name} has no type")
    elif types[0].lower() != "switch" and not any(a.startswith("Validate") for a in attributes):
        found.append(f"parameter ${name} has no [Validate...] attribute")
    return found


def settings_problems(rest: str, where: str) -> list[str]:
    first = [line.strip() for line in rest.splitlines() if line.strip()][: len(SETTINGS)]
    return [f"{where}: {setting}" for setting in SETTINGS if setting not in first]


def script_problems(lines: list[str]) -> list[str]:
    usage = len(lines) > 1 and lines[1].startswith("# usage: ")
    found = [] if usage else ["line 2 must be # usage: ..."]
    body = "\n".join(lines[2 if usage else 1 :]).lstrip()
    header = PARAM.match(body)
    if header is None:
        return [*found, "[CmdletBinding()] and param(...) must follow the usage line"]
    close = matching(body, header.end() - 1)
    for name, attributes in parameters(body[header.end() : close]):
        found += parameter_problems(name, attributes)
    return found + settings_problems(body[close + 1 :], "after param(...)")


def problems(name: str, text: str) -> list[str]:
    lines = text.splitlines()
    found = [] if lines and lines[0].strip() == REQUIRES else [f"line 1 must be {REQUIRES}"]
    if name.endswith(".psm1"):
        return found + settings_problems("\n".join(lines[1:]), "after #Requires")
    return found + script_problems(lines)


def main(paths: list[str]) -> None:
    found = [f"{path}: {p}" for path in paths for p in problems(path, Path(path).read_text())]
    for line in found:
        print(line)
    sys.exit(1 if found else 0)


if __name__ == "__main__":
    main(sys.argv[1:])
