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
"""The files php-test carries (userland/nonos_php/suite): cases.txt, one
NAME.case for each of its run lines, made from NAME.phpt of the PHP source
tree, and every file of the test directories that is not a .phpt (the
helpers and data the tests include and read). cases.txt must be the list
select.py makes of that tree, so the carried list is the chosen one.

NAME.case holds the sections the runner runs, each as a line `KEY SIZE`,
SIZE bytes and a newline, in this order: INI (when the test has one: the
settings as `php -d` passes them, one a line), SKIPIF, FILE, CLEAN (each
when the test has it), then EXPECT (the trimmed text the trimmed output
must equal) or RE (the pattern it must match whole: phpt.expectation)."""

import os
import re

from . import phpt, select


class Refused(Exception):
    pass


def ini(text):
    """The INI section as run-tests.php passes it to php -d: name=value,
    the last of a name kept, and a value that starts with neither a letter,
    a digit nor a quote quoted, as -d of the CLI program quotes it."""
    out = {}
    for line in re.split(rb"[\n\r]+", text):
        if b"=" not in line:
            continue
        name, value = (p.strip() for p in line.split(b"=", 1))
        if value and not (value[:1].isalnum() or value[:1] in b"\"'"):
            value = b'"' + value + b'"'
        out[name] = value
    return b"".join(n + b"=" + v + b"\n" for n, v in out.items())


def case(data):
    """NAME.case of the .phpt bytes `data`."""
    secs = phpt.sections(data)
    kind, want = phpt.expectation(secs)
    parts = []
    if "INI" in secs:
        parts.append(("INI", ini(secs["INI"])))
    parts += [(k, secs[k]) for k in ("SKIPIF", "FILE", "CLEAN") if k in secs]
    parts.append((kind, want))
    return b"".join(b"%s %d\n%s\n" % (k.encode(), len(v), v) for k, v in parts)


def listed(cases_txt):
    """(run, skip) of cases.txt: `run NAME` and `skip NAME REASON` lines."""
    run, skip = [], []
    with open(cases_txt, encoding="utf-8") as f:
        for line in f:
            if not line.strip() or line.startswith("#"):
                continue
            words = line.rstrip("\n").split(" ", 2)
            if words[0] == "run" and len(words) == 2:
                run.append(words[1])
            elif words[0] == "skip" and len(words) == 3:
                skip.append((words[1], words[2]))
            else:
                raise Refused(f"{cases_txt}: not a case line: {line.strip()}")
    return run, skip


def written(tree):
    """cases.txt as select.py makes it of `tree`."""
    run, left = select.chosen(tree)
    lines = [f"run {n}" for n in run] + [f"skip {n} {why}" for n, why in left]
    return "# Made by python3 -m nonos_php.pack --cases (tools/nonos_php/select.py).\n" + "\n".join(lines) + "\n"


def carried(tree, suite):
    """Every (name, bytes) php-test carries, sorted by name."""
    path = os.path.join(suite, "cases.txt")
    with open(path, encoding="utf-8") as f:
        text = f.read()
    if text != written(tree):
        raise Refused(f"{path} is not the list select.py makes of {tree}")
    run, _ = listed(path)
    out = {"cases.txt": text.encode("utf-8")}
    for name in run:
        with open(os.path.join(tree, name + ".phpt"), "rb") as f:
            out[name + ".case"] = case(f.read())
    for top in select.DIRS:
        for d, _, files in os.walk(os.path.join(tree, top)):
            for f in files:
                if not f.endswith(".phpt"):
                    with open(os.path.join(d, f), "rb") as src:
                        out[os.path.relpath(os.path.join(d, f), tree)] = src.read()
    return sorted(out.items())
