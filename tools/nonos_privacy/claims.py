# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""PV7: every privacy claim published with its measurement beside it.

A claim word (private, anonymous, no telemetry, ...) passes when its sentence
or the next one carries a measured number, a docs/ or receipts/ path, or a PV
row or test name in backticks. Unbreakable, quantum-proof and untraceable never
pass. Exit 0 pass, 1 fail, 2 a document unreadable."""

import os
import sys
from pathlib import Path

from .claims_text import NEVER, unbacked

TAG = "[pv7]"
ROOT = Path(__file__).resolve().parent.parent.parent
SUFFIXES = {".md", ".html", ".txt"}


class Unreadable(Exception):
    """A document that could not be read; the run exits 2."""


def add(subparsers):
    p = subparsers.add_parser("pv7", help=__doc__.split("\n", 1)[0], description=__doc__)
    p.add_argument("paths", nargs="*", help="files or directories (default: README.md and docs/ at the repo root)")
    p.add_argument("--words-only", action="store_true",
                   help=f"only flag the words never allowed: {', '.join(NEVER)}")
    p.set_defaults(func=run)
    return p


def walk_error(e):
    raise Unreadable(f"{e.filename}: {e.strerror or e}")


def documents(paths):
    """Every document to read: named files as given, directories walked for .md, .html and .txt."""
    for root in paths:
        root = Path(root)
        if root.is_file():
            yield root
        elif root.is_dir():
            for d, dirs, names in os.walk(root, onerror=walk_error):
                dirs[:] = sorted(x for x in dirs if not x.startswith("."))
                yield from (Path(d) / n for n in sorted(names) if Path(n).suffix.lower() in SUFFIXES)
        else:
            raise Unreadable(f"{root}: no such file or directory")


def read(path):
    try:
        return path.read_bytes().decode("utf-8", "replace")
    except OSError as e:
        raise Unreadable(f"{path}: {e.strerror or e}") from e


def run(args):
    paths = args.paths
    if not paths:
        paths = [p for p in (ROOT / "README.md", ROOT / "docs") if p.exists()]
        if not paths:
            print(f"{TAG} cannot read input: neither README.md nor docs/ under {ROOT}", file=sys.stderr)
            return 2
    bad, total, count = 0, 0, 0
    try:
        for path in documents(paths):
            found, claims = unbacked(read(path), args.words_only)
            count, total, bad = count + 1, total + claims, bad + len(found)
            for line, sentence, words in found:
                text = " ".join(sentence.split())
                text = text if len(text) <= 160 else text[:157] + "..."
                print(f"{TAG} {path}:{line}: {', '.join(words)}: {text}")
    except Unreadable as e:
        print(f"{TAG} cannot read input: {e}", file=sys.stderr)
        return 2
    kind = "never-allowed words" if args.words_only else "claims"
    if bad:
        print(f"{TAG} FAIL {bad} of {total} {kind} without a measurement beside them, in {count} documents")
        return 1
    print(f"{TAG} PASS {total} {kind}, each with a measurement beside it, in {count} documents")
    return 0
