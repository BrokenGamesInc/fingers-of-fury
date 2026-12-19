#!/usr/bin/env python3
# usage: scripts/workspace.py crates|bins|libs|deps|roots (reads cargo metadata; deps and roots print: crate, item)
import json
import subprocess
import sys
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import PurePath
from typing import Any, BinaryIO

type Metadata = dict[str, Any]


@dataclass(frozen=True)
class Crate:
    name: str
    dir: str
    published: bool
    dev: tuple[str, ...]
    bins: tuple[str, ...]


def crate_of(package: Metadata, root: PurePath) -> Crate:
    dependencies: list[Metadata] = package["dependencies"]
    targets: list[Metadata] = package["targets"]
    return Crate(
        name=str(package["name"]),
        dir=PurePath(package["manifest_path"]).parent.relative_to(root).as_posix(),
        published=package["publish"] != [],
        dev=tuple(sorted(str(d["name"]) for d in dependencies if d["kind"] == "dev")),
        bins=tuple(str(t["name"]) for t in targets if "bin" in t["kind"]),
    )


def crates(metadata: Metadata) -> list[Crate]:
    members = set(metadata["workspace_members"])
    root = PurePath(metadata["workspace_root"])
    packages: list[Metadata] = metadata["packages"]
    return sorted((crate_of(p, root) for p in packages if p["id"] in members), key=lambda crate: crate.name)


ROOT_KINDS = {"lib", "bin", "proc-macro"}


def roots(metadata: Metadata) -> list[tuple[str, str]]:
    members = set(metadata["workspace_members"])
    root = PurePath(metadata["workspace_root"])
    packages: list[Metadata] = sorted((p for p in metadata["packages"] if p["id"] in members), key=lambda p: p["name"])
    return [
        (str(p["name"]), PurePath(t["src_path"]).relative_to(root).as_posix())
        for p in packages
        for t in p["targets"]
        if ROOT_KINDS.intersection(t["kind"])
    ]


LIB_KINDS = {"lib", "rlib", "proc-macro"}


def libs(metadata: Metadata) -> list[str]:
    members = set(metadata["workspace_members"])
    packages: list[Metadata] = metadata["packages"]
    return sorted(
        str(p["name"])
        for p in packages
        if p["id"] in members and any(LIB_KINDS.intersection(t["kind"]) for t in p["targets"])
    )


def built_on(node: Metadata) -> list[str]:
    deps: list[Metadata] = node["deps"]
    return [str(d["pkg"]) for d in deps if any(k["kind"] != "dev" for k in d["dep_kinds"])]


def closure(start: str, edges: dict[str, list[str]]) -> set[str]:
    seen: set[str] = set()
    todo = list(edges[start])
    while todo:
        current = todo.pop()
        if current not in seen:
            seen.add(current)
            todo.extend(edges[current])
    return seen


def reaches(metadata: Metadata) -> dict[str, tuple[str, ...]]:
    packages: list[Metadata] = metadata["packages"]
    nodes: list[Metadata] = metadata["resolve"]["nodes"]
    names = {str(p["id"]): str(p["name"]) for p in packages}
    edges = {str(n["id"]): built_on(n) for n in nodes}
    members: list[str] = metadata["workspace_members"]
    return {names[m]: tuple(sorted({names[d] for d in closure(m, edges)})) for m in members}


def load(*, resolved: bool = False) -> Metadata:
    command = ["cargo", "metadata", "--format-version", "1", "--locked", *([] if resolved else ["--no-deps"])]
    return json.loads(subprocess.run(command, check=True, capture_output=True, text=True).stdout)


# WHY: callers read these paths with grep and read, which do not tolerate a CR before the newline
OUT: BinaryIO = sys.stdout.buffer


def emit(lines: list[str], out: BinaryIO) -> None:
    out.writelines(f"{line}\n".encode() for line in lines)


def crate_lines() -> list[str]:
    return [
        f"{crate.name}\t{crate.dir}\t{'yes' if crate.published else 'no'}\t{','.join(crate.dev)}"
        for crate in crates(load())
    ]


def root_lines() -> list[str]:
    return [f"{crate}\t{path}" for crate, path in roots(load())]


def dep_lines() -> list[str]:
    return [f"{crate}\t{dep}" for crate, deps in sorted(reaches(load(resolved=True)).items()) for dep in deps]


MODES: dict[str, Callable[[], list[str]]] = {
    "crates": crate_lines,
    "bins": lambda: [name for crate in crates(load()) for name in crate.bins],
    "libs": lambda: libs(load()),
    "deps": dep_lines,
    "roots": root_lines,
}


def main(args: list[str]) -> None:
    lines = MODES.get(args[0] if len(args) == 1 else "")
    if lines is None:
        sys.exit("usage: scripts/workspace.py crates|bins|libs|deps|roots")
    emit(lines(), OUT)
    OUT.flush()


if __name__ == "__main__":
    main(sys.argv[1:])
