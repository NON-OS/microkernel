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
"""The RUN lines of a test of test/embedded, read as the build of one case:
the flags its Swift file is compiled with, a link with the C helpers of
Inputs/print.c alone, and a run whose output FileCheck holds to the CHECK
lines of the test. Any other RUN line makes the test a skip (Skip)."""

import re
import shlex


class Skip(Exception):
    """A test the program leaves out, with the reason."""


# Flags taken as they are, flags taken with the word after them, and the
# driver flag with no meaning for one whole-module compile of the frontend.
ALONE = frozenset(["-parse-as-library", "-O", "-Osize", "-Onone", "-enable-builtin-module",
                   "-enforce-exclusivity=none", "-disable-objc-interop", "-no-allocations",
                   "-disable-access-control", "-throws-as-traps", "-g"])
PAIRED = frozenset(["-enable-experimental-feature", "-runtime-compatibility-version",
                    "-Xllvm", "-swift-version"])
DROPPED = frozenset(["-wmo"])
IR = frozenset(["-emit-ir", "-emit-irgen", "-emit-sil"])
RUN = "%target-run %t/a.out | %FileCheck %s"
PRINT = "%target-clang -x c -c %S/Inputs/print.c -o %t/print.o"
BUILT = ["%s", "-o", "%t/a.out"]


def commands(lines):
    """The RUN commands, each joined across its continuation lines."""
    out, part = [], ""
    for line in lines:
        m = re.match(r"//\s*RUN:(.*)$", line)
        if not m:
            continue
        text = m.group(1).strip()
        if text.endswith("\\"):
            part += text[:-1] + " "
        else:
            out.append((part + text).strip())
            part = ""
    if part:
        raise Skip("a RUN line ends in a continuation")
    return out


def flags(words):
    """The frontend flags of driver or frontend WORDS (-Xfrontend passes
    the flag after it to the frontend, which this compile is)."""
    words, out, i = [w for w in words if w != "-Xfrontend"], [], 0
    while i < len(words):
        w = words[i]
        if w in DROPPED or w in ALONE:
            out += [] if w in DROPPED else [w]
            i += 1
        elif w in PAIRED and i + 1 < len(words):
            out += [w, words[i + 1]]
            i += 2
        else:
            raise Skip(f"a flag the build does not take: {w}")
    if "Embedded" not in [b for a, b in zip(out, out[1:]) if a == "-enable-experimental-feature"]:
        raise Skip("its compile is not of Embedded Swift")
    return tuple(out)


def frontend(words):
    """The flags of `%target-swift-frontend ... %s ... -c -o %t/X.o`."""
    if "-c" not in words or "%s" not in words or "-o" not in words:
        raise Skip("a frontend RUN line that does not compile the test to an object")
    i = words.index("-o")
    if i + 1 >= len(words) or not re.fullmatch(r"%t/[\w.-]+\.o", words[i + 1]):
        raise Skip("a frontend RUN line with an output the build does not take")
    rest = [w for j, w in enumerate(words) if w not in ("-c", "%s") and j not in (i, i + 1)]
    return flags(rest)


def link(words):
    """Refuse a link of anything but the objects of the test."""
    extra = [w for w in words if w not in ("%target-clang-resource-dir-opt", "-dead_strip")
             and not re.fullmatch(r"%t/[\w.-]+\.o", w)]
    if extra != ["-o", "%t/a.out"]:
        raise Skip("a link RUN line the build does not take")


def plan(lines):
    """The frontend flags of each build of the test of LINES, or Skip: one
    a %target-run-simple-swift line (lit runs each), or the one compile a
    run of %t/a.out follows; each is linked with Inputs/print.c."""
    simples, compiled, ran = [], None, False
    for cmd in commands(lines):
        simple = re.fullmatch(r"%target-run-simple-swift\((.*)\)\s*\|\s*%FileCheck %s", cmd)
        if simple:
            simples.append(flags(shlex.split(simple.group(1))))
            continue
        words = shlex.split(cmd)
        head = words[0] if words else ""
        if head == "%target-swift-frontend" and IR & set(words) and "--check-prefix" in cmd:
            continue  # a check of the compiler, not of the run
        if cmd in (RUN, PRINT, "%empty-directory(%t)"):
            ran = ran or cmd == RUN
        elif head == "%target-swift-frontend" and compiled is None:
            compiled = frontend(words[1:])
        elif head == "%target-build-swift" and compiled is None and words[-3:] == BUILT:
            compiled = flags(words[1:-3])
        elif head == "%target-clang" and "-x" not in words:
            link(words[1:])
        else:
            raise Skip(f"a RUN line the build does not take: {head or cmd}")
    if (compiled is None) == ran or not (simples or compiled):
        raise Skip("no compile of the test with a run of its program")
    return simples + ([compiled] if compiled is not None else [])
