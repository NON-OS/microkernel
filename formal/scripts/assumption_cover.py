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

"""Every Lean file of a tree that holds a theorem is in the assumption table
of the tree, or is imported, directly or through others, by a file that is.
A theorem outside both has no compiler assumption stated for it (F-12).

Usage: assumption_cover.py TREE SRC    reads TREE/assumptions.json
       assumption_cover.py --self-test
"""

import json
import re
import sys
import tempfile
from pathlib import Path

IMPORT = re.compile(r"^import\s+(\S+)", re.M)
THEOREM = re.compile(r"^(?:private\s+)?theorem\s", re.M)


def uncovered(tree, src):
    """The files under TREE/SRC with a theorem that no table entry reaches."""
    listed = {e["file"] for e in json.loads((tree / "assumptions.json").read_text())}
    texts = {p.relative_to(tree).as_posix(): p.read_text() for p in (tree / src).rglob("*.lean")}
    reached, todo = set(), list(listed)
    while todo:
        for mod in IMPORT.findall(texts.get(todo.pop(), "")):
            f = mod.replace(".", "/") + ".lean"
            if f not in reached:
                reached.add(f)
                todo.append(f)
    return sorted(f for f, t in texts.items() if THEOREM.search(t) and f not in listed | reached)


def self_test():
    with tempfile.TemporaryDirectory() as d:
        tree = Path(d)
        (tree / "S/Deep").mkdir(parents=True)
        (tree / "S/Top.lean").write_text("import S.Deep.Lemma\ntheorem top : True := trivial\n")
        (tree / "S/Deep/Lemma.lean").write_text("private theorem l : True := trivial\n")
        (tree / "S/Defs.lean").write_text("def d : Nat := 0\n")
        (tree / "assumptions.json").write_text(json.dumps([{"file": "S/Top.lean"}]))
        assert uncovered(tree, "S") == [], "a listed file, its import or a file of defs was refused"
        (tree / "S/Loose.lean").write_text("theorem loose : True := trivial\n")
        assert uncovered(tree, "S") == ["S/Loose.lean"], "a theorem no entry reaches passed"
    print("assumption-cover: self-test passed")


def main():
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    tree, src = Path(sys.argv[1]), sys.argv[2]
    loose = uncovered(tree, src)
    if loose:
        sys.exit(f"assumption-cover: no entry reaches {', '.join(loose)}; list a theorem of each")
    print(f"assumption-cover: every theorem file of {sys.argv[1]}/{src} reached")


main()
