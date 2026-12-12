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
"""Each run line of the case list as one module of the haskell-test
program: the source of the test with its module named after the case and
the flags of its all.T entry as its OPTIONS_GHC, and Cases.hs, the list of
their main actions in the order of the list.

    python3 -m nonos_haskell.wrap TREE OUT    write the modules into OUT"""

import os
import re
import sys

from . import select

HEADER = re.compile(r"^module\s+Main\b", re.M)


def module_of(name):
    """The module of the case NAME (DIR/X.hs): Case_ and its letters."""
    return "Case_" + re.sub(r"[^A-Za-z0-9]", "_", name[:-3])


def header_at(text):
    """The offset of the first token after the leading blanks, line
    comments and block comments (pragmas among them), where a module
    header may stand."""
    i, n = 0, len(text)
    while i < n:
        if text[i].isspace():
            i += 1
        elif text.startswith("--", i) and not re.match(r"--+[!#$%&*+./<=>?@\\^|~:]", text[i:]):
            j = text.find("\n", i)
            i = n if j < 0 else j + 1
        elif text.startswith("{-", i):
            depth, i = 1, i + 2
            while i < n and depth:
                if text.startswith("{-", i):
                    depth, i = depth + 1, i + 2
                elif text.startswith("-}", i):
                    depth, i = depth - 1, i + 2
                else:
                    i += 1
        else:
            return i
    return n


def wrapped(text, name, flags):
    """The source of case NAME: its module renamed, or a header given."""
    mod = module_of(name)
    if HEADER.search(text):
        body = HEADER.sub(f"module {mod}", text, count=1)
    else:
        at = header_at(text)
        body = text[:at] + f"module {mod} (main) where\n" + text[at:]
    pragma = f"{{-# OPTIONS_GHC {flags} #-}}\n" if flags else ""
    return pragma + body


def cases_module(names):
    """Cases.hs: the main of every case, as an action of no result."""
    imports = "".join(f"import qualified {module_of(n)}\n" for n in names)
    acts = ",\n  ".join(f"() <$ {module_of(n)}.main" for n in names)
    return ("-- The cases of haskell-test, in the order of cases.txt\n"
            "-- (tools/nonos_haskell/wrap.py wrote this file).\n"
            f"module Cases (cases) where\n{imports}\ncases :: [IO ()]\ncases =\n  [ {acts}\n  ]\n")


def write(tree, out):
    """Every run line as OUT/Case_*.hs, and OUT/Cases.hs; returns the names."""
    tests = os.path.join(tree, "testsuite", "tests")
    runs = [(n, flags) for n, flags, why in select.choose(tree) if why is None]
    os.makedirs(out, exist_ok=True)
    for name, flags in runs:
        with open(os.path.join(tests, name), encoding="utf-8") as f:
            text = f.read()
        with open(os.path.join(out, module_of(name) + ".hs"), "w", encoding="utf-8") as f:
            f.write(wrapped(text, name, flags))
    with open(os.path.join(out, "Cases.hs"), "w", encoding="utf-8") as f:
        f.write(cases_module([n for n, _ in runs]))
    return [n for n, _ in runs]


if __name__ == "__main__":
    print(len(write(sys.argv[1], sys.argv[2])), "cases")
