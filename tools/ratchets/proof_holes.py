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
"""A number in CI that moves one way only."""
"""Proof holes in the extraction corpus may only go away.

Aeneas writes `sorry` for a body it cannot translate. Such a function is in
the corpus by name only: no theorem over it can close (the axiom profile
rejects sorryAx), and it is not counted as extracted. tools/extraction
refuses a new module that holds one; this holds the modules already listed
to the same rule. verification/extraction/proof-holes.txt names every
declaration with a hole, one per line as "<module>/<file> <declaration>":

  a hole not in the list fails: a new one may not land;
  a listed one that is gone fails until its line is removed, so the list,
  and the scoreboard that cites it, stay exact.

Usage, from the repository root:
    python3 tools/ratchets/proof_holes.py           check
    python3 tools/ratchets/proof_holes.py --shrink  drop the lines of fixed holes
"""

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "extraction"))
import holes  # noqa: E402

CORPUS = Path("verification/extraction/lean/NonosExtraction")
LIST = Path("verification/extraction/proof-holes.txt")


def found(root):
    """Every (module/file, declaration) with a hole under `root`."""
    out = set()
    for f in sorted((root / CORPUS).rglob("*.lean")):
        if "/.lake/" in str(f):
            continue
        where = str(f.relative_to(root / CORPUS).with_suffix(""))
        for name in holes.holed_defs(f.read_text(errors="replace")):
            out.add((where, name))
    return out


def listed(path):
    rows = set()
    for line in path.read_text().splitlines():
        line = line.strip()
        if line and not line.startswith("#"):
            where, name = line.split(None, 1)
            rows.add((where, name))
    return rows


def render(rows, head):
    return head + "".join("%s %s\n" % r for r in sorted(rows))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--root", default=".")
    ap.add_argument("--shrink", action="store_true")
    a = ap.parse_args(argv)
    root = Path(a.root)
    path = root / LIST
    text = path.read_text()
    head = "".join(l + "\n" for l in text.splitlines() if l.startswith("#"))
    now, was = found(root), listed(path)
    new, gone = sorted(now - was), sorted(was - now)
    for where, name in new:
        print("::error::new proof hole: %s in %s" % (name, where), file=sys.stderr)
    if new:
        return 1
    if gone and a.shrink:
        path.write_text(render(now, head))
        print("[proof-holes] %d fixed, %d left" % (len(gone), len(now)))
        return 0
    for where, name in gone:
        print("::error::%s in %s has no hole now: remove its line (--shrink)"
              % (name, where), file=sys.stderr)
    print("[proof-holes] %d listed, %d found" % (len(was), len(now)))
    return 1 if gone else 0


if __name__ == "__main__":
    sys.exit(main())
