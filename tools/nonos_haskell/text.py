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
"""The files of a test and what its source asks: whether one module of the
haskell-test program, run as one case with an empty standard input and
its standard output compared, gives the test as the testsuite runs it."""

import os
import re

# What a source may use that one case of one program cannot give it, and
# why; the first that matches names the reason.
ASKS = [(re.compile(p, re.M), w) for p, w in (
    (r"\bTemplateHaskell\b|^\s*\$\(|\[\|", "Template Haskell, which a cross compiler does not run"),
    (r"\bgetArgs\b|\bgetProgName\b|\bwithArgs\b|\bgetExecutablePath\b",
     "reads the arguments or the name of its program"),
    (r"System\.Process|\bforkProcess\b|\brawSystem\b", "starts another process"),
    (r"System\.Posix\.Signals|\binstallHandler\b|\braiseSignal\b", "sends or catches a signal"),
    (r'"wrapper"', "makes a C callback at run time, memory written and then run"),
    (r"^foreign\s+export\b", "exports a C symbol, which two cases could both define"),
    (r"\bgetContents\b|\bgetLine\b|\binteract\b|\bstdin\b|\bgetChar\b",
     "reads the standard input, one handle every case shares"),
    (r"\bsetUncaughtExceptionHandler\b|\bsetNumCapabilities\b|\bsetAllocationCounter\b",
     "changes a setting of the whole program"),
    (r"\bperformBlockingMajorGC\b|\bGHC\.Stats\b|\bgetRTSStats\b",
     "reads counters of the whole program, which earlier cases move"),
    (r"^import\s+(?:qualified\s+)?(?:Data\.ByteString|Data\.Text|System\.Directory|System\.FilePath"
     r"|Control\.Monad\.State|Data\.Time)\b",
     "imports a library build.sh does not build"),
)]
HEADER = re.compile(r"^module\s+([\w.]+)", re.M)
IMPORT = re.compile(r"^import\s+(?:safe\s+)?(?:qualified\s+)?([\w.]+)", re.M)


def stdout_of(path):
    """The expected output of the test PATH (DIR/X.hs): X.stdout-ws-64,
    else X.stdout; None when it has neither."""
    stem = path[:-3]
    for end in (".stdout-ws-64", ".stdout"):
        if os.path.isfile(stem + end):
            return stem + end
    return None


def empty_or_none(path):
    return not os.path.exists(path) or os.path.getsize(path) == 0


def why_not(path):
    """None when the test of source PATH runs as one case, else why not."""
    stem, here = path[:-3], os.path.dirname(path)
    if not os.path.isfile(path):
        return "its source is not one .hs file"
    if stdout_of(path) is None:
        return "has no .stdout file to compare"
    if os.path.exists(stem + ".stdin"):
        return "reads a .stdin file of its own"
    if not all(empty_or_none(stem + e) for e in (".stderr", ".stderr-ws-64")):
        return "expects output on its standard error"
    with open(path, encoding="utf-8", errors="replace") as f:
        text = f.read()
    m = HEADER.search(text)
    if m and m.group(1) != "Main":
        return f"its module is {m.group(1)}, not Main"
    for name in IMPORT.findall(text):
        local = os.path.join(here, *name.split("."))
        if os.path.exists(local + ".hs") or os.path.exists(local + ".lhs"):
            return f"imports {name}, a module of its directory"
    for pattern, why in ASKS:
        if pattern.search(text):
            return why
    return None
