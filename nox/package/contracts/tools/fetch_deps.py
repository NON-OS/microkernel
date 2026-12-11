#!/usr/bin/env python3
"""Fetch the pinned Solidity dependencies named in deps.lock into lib/.

Each dependency is cloned at its tag, and the clone is accepted only when
both its commit and its tree hash equal the pinned values, so a moved tag or
a rewritten history is refused rather than built against. An existing
checkout that already matches is left alone.
"""

import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def git(*args, cwd=None):
    return subprocess.run(
        ["git", *args], cwd=cwd, check=True, capture_output=True, text=True
    ).stdout.strip()


def pinned():
    for line in (ROOT / "deps.lock").read_text().splitlines():
        if line and not line.startswith("#"):
            yield line.split()


def matches(path, commit, tree):
    if not (path / ".git").exists():
        return False
    return git("rev-parse", "HEAD", "HEAD^{tree}", cwd=path).split() == [commit, tree]


def main():
    failed = False
    for name, url, tag, commit, tree in pinned():
        path = ROOT / "lib" / name
        if not matches(path, commit, tree):
            subprocess.run(["rm", "-rf", str(path)], check=True)
            git("clone", "--quiet", "--depth", "1", "--branch", tag, url, str(path))
        if matches(path, commit, tree):
            print(f"{name} {tag} {commit[:12]} ok")
        else:
            print(f"{name}: {tag} is not the pinned commit and tree", file=sys.stderr)
            failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
