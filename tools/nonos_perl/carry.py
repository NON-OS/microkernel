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
"""The files perl-test carries (userland/nonos_perl/suite): cases.txt, the
file of t/ each of its run lines names and the files carry.txt names, each
from the Perl build tree. A case name that is not a file of op/, re/ or
uni/, a line of either list it does not know, or a file the build tree
lacks refuses the whole set."""

import os
import re

# A case: a test file of t/op, t/re or t/uni, as test/records names them.
CASE = re.compile(r"(?:op|re|uni)/[A-Za-z0-9_.-]+\.t")


class Refused(Exception):
    pass


def lines(path):
    """The lines of `path` that are neither blank nor a comment, split."""
    with open(path, encoding="utf-8") as f:
        return [l.split(None, 2) for l in f if l.strip() and not l.startswith("#")]


def cases(cases_txt):
    """(run, skip): the names of the run lines, and (name, reason) of the
    skip lines, of cases.txt, in their order."""
    run, skip = [], []
    for words in lines(cases_txt):
        if len(words) < 2 or not CASE.fullmatch(words[1]):
            raise Refused(f"{cases_txt}: not a case line: {' '.join(words)}")
        if words[0] == "run" and len(words) == 2:
            run.append(words[1])
        elif words[0] == "skip" and len(words) == 3:
            skip.append((words[1], words[2].strip()))
        else:
            raise Refused(f"{cases_txt}: not a case line: {' '.join(words)}")
    named = run + [n for n, _ in skip]
    if len(set(named)) != len(named):
        raise Refused(f"{cases_txt}: a case is named twice")
    if not run:
        raise Refused(f"{cases_txt}: names no case to run")
    return run, skip


def carried(build, suite):
    """Every (name, path) perl-test carries, sorted by name."""
    run, _ = cases(os.path.join(suite, "cases.txt"))
    out = {"cases.txt": os.path.join(suite, "cases.txt")}
    for name in run:
        out[f"t/{name}"] = os.path.join(build, "t", name)
    for words in lines(os.path.join(suite, "carry.txt")):
        if len(words) != 1 or not words[0].startswith(("lib/", "t/", "regen/")):
            raise Refused(f"{suite}/carry.txt: not a file of the build tree: {' '.join(words)}")
        out[words[0]] = os.path.join(build, words[0])
    missing = sorted(n for n, p in out.items() if not os.path.isfile(p))
    if missing:
        raise Refused(f"not in the build tree {build}: {', '.join(missing[:3])}")
    return sorted(out.items())
