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
"""The test files of the release that r-test may carry, read from the
tests/Makefile.common and tests/Makefile.in of the pinned tarball, as
`make check-all` takes them when R is configured without the recommended
packages, each with the compare rule make gives it and whether make runs
it with R2 (no LC_ALL=C, no LANGUAGE=en, no SRCDIR)."""

import os
import re

# (variable, rule): diff fails on a difference from the .Rout.save
# (RVAL_IF_DIFF=1), note records it (RVAL_IF_DIFF=0), status reads the
# exit status alone (test-Regexp). In the order of the runner page.
SETS = (
    ("test-src-strict-1", "diff"), ("test-src-sloppy-a", "note"), ("test-src-dt", "note"),
    ("test-src-reg-1", "diff"), ("test-src-reg-enc", "note"), ("test-src-reg3", "note"),
    ("test-src-isas", "diff"), ("test-src-primitive", "note"), ("test-src-random", "diff"),
    ("test-src-tz", "note"), ("test-src-cond", "note"), ("test-src-regexp", "status"),
)
# The variables whose files make runs with $(R2).
R2_SETS = ("test-src-reg-enc", "test-src-reg3", "test-src-regexp")
# Files of the other sets of check-all, left out of r-test, with the reason.
LEFT_OUT = {
    "internet.R": "the network: r-test holds no network capability",
    "internet2.R": "the network: r-test holds no network capability",
    "libcurl.R": "the network: r-test holds no network capability",
    "download.file.R": "the network: r-test holds no network capability",
    "sockets.R": "the network: r-test holds no network capability",
    "CRANtools.R": "the network: r-test holds no network capability",
    "reg-large.R": "memory past what the capsule is given",
    "no-segfault.R": "hours on the build machine",
    "misc-devel.R": "graphics devices the build leaves out",
    "demos.R": "graphics devices the build leaves out",
    "demos2.R": "graphics devices the build leaves out",
    "reg-tests-3.R": "the recommended packages",
    "reg-examples3.R": "the recommended packages",
    "eval-etc-2.R": "the recommended packages",
}
ASSIGN = re.compile(r"^(@USE_RECOMMENDED_PACKAGES_FALSE@)?([A-Za-z0-9_-]+)\s*=\s*(.*)$")
REF = re.compile(r"\$[({]([A-Za-z0-9_-]+)[)}]")


def variables(path, prefixed):
    """The assignments of a makefile: joined continuation lines, comments
    left out; with `prefixed`, only those of the configure value
    USE_RECOMMENDED_PACKAGES_FALSE."""
    with open(path, encoding="utf-8") as f:
        text = f.read().replace("\\\n", " ")
    out = {}
    for line in text.splitlines():
        m = ASSIGN.match(line)
        if m and bool(m.group(1)) == prefixed and not line.startswith("\t"):
            out[m.group(2)] = m.group(3).split("#", 1)[0]
    return out


def expand(values, name, depth=0):
    """The words of variable NAME, references expanded."""
    if depth > 16:
        raise SystemExit(f"nonos_r: {name} refers to itself")
    words = []
    for w in values.get(name, "").split():
        m = REF.fullmatch(w)
        words += expand(values, m.group(1), depth + 1) if m else [w]
    return words


def read(tree):
    """[(file, rule, r2)] of the sets, in the order of SETS."""
    tests = os.path.join(tree, "tests")
    values = variables(os.path.join(tests, "Makefile.common"), False)
    values.update(variables(os.path.join(tests, "Makefile.in"), True))
    out, seen = [], set()
    for var, rule in SETS:
        words = expand(values, var)
        if not words:
            raise SystemExit(f"nonos_r: {var} names no file")
        for w in words:
            if w in seen:
                raise SystemExit(f"nonos_r: {w} is in two sets")
            seen.add(w)
            out.append((w, rule, var in R2_SETS))
    return out
