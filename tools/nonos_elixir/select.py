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
"""The file list of elixir-test, files.txt, from the test files of
lib/elixir/test/elixir of the pinned release:

    python3 -m nonos_elixir.select TESTDIR > files.txt

Every *_test.exs under TESTDIR, in the order of its path, is a line `run
NAME`. A line of the file that meets one of REASONS, the first in their
order, leaves out the test whose body holds it, a line `part NAME LINE:
WHY` after `run NAME`, LINE the line of that test; a line that meets one
outside the body of a test, in a helper or a setup that every test may
reach, leaves out the file, a line `skip NAME: WHY`. A test is `test ...
do` up to the `end` at its indentation, as the formatter of the release
lays every file out. A call made through apply or a variable module is
not seen: such a test runs, and fails if the call fails."""

import os
import re
import sys

REASONS = (
    ("ends or restarts the emulator the runner is in",
     re.compile(r"\bSystem\.(halt|stop)\b|:init\.(stop|restart|reboot)\b|:erlang\.halt\b")),
    ("starts or reaches another node",
     re.compile(r":peer\.|\bNode\.(spawn\w*|connect|monitor|start)\b|:net_kernel\.|:rpc\.")),
    ("starts a program or a port: NONOS starts no process from here",
     re.compile(r":os\.cmd\b|\bSystem\.(cmd|shell)\b|\bPort\.open\b|\bopen_port\b|"
                r"(?<![\w.:])(elixirc|elixir|iex)\(")),
    ("uses the network", re.compile(r":gen_(tcp|udp|sctp)\.|:socket\.|:inet_res\.|:httpc\.")),
    ("loads a shared object", re.compile(r":erl_ddll\.|:erlang\.load_nif\b")),
)
TEST = re.compile(r"^(\s*)(\w+_)?test\b.*\bdo\s*$")


def reason(line):
    """(why, the call) for the first reason the line meets, or None."""
    for why, pattern in REASONS:
        m = pattern.search(line)
        if m:
            return why, m.group(0).rstrip("(.")
    return None


def tests(lines):
    """(first, last) line numbers, from 1, of each test body."""
    out = []
    for i, line in enumerate(lines):
        m = TEST.match(line)
        if not m:
            continue
        end = re.compile(r"^" + m.group(1) + r"end\b")
        for j in range(i + 1, len(lines)):
            if end.match(lines[j]):
                out.append((i + 1, j + 1))
                break
    return out


def judge(text):
    """('skip', WHY) or ('run', [(LINE, WHY)]) for the text of a test file."""
    lines = text.split("\n")
    bodies = tests(lines)
    parts = {}
    for n, line in enumerate(lines, 1):
        found = reason(line)
        if not found:
            continue
        why = f"{found[0]} ({found[1]}, line {n})"
        inside = [first for first, last in bodies if first < n < last]
        if not inside:
            return "skip", why
        parts.setdefault(max(inside), why)
    return "run", sorted(parts.items())


def listing(testdir):
    """The lines of files.txt for the test files under `testdir`."""
    names = []
    for d, subs, files in os.walk(testdir):
        subs.sort()
        names += [os.path.relpath(os.path.join(d, f), testdir).replace(os.sep, "/")
                  for f in files if f.endswith("_test.exs")]
    out = ["# Made by python3 -m nonos_elixir.select (tools/nonos_elixir/select.py)."]
    for name in sorted(names):
        with open(os.path.join(testdir, name), encoding="utf-8") as f:
            kind, what = judge(f.read())
        if kind == "skip":
            out.append(f"skip {name}: {what}")
            continue
        out.append(f"run {name}")
        out += [f"part {name} {line}: {why}" for line, why in what]
    return out


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if len(argv) != 1 or not os.path.isdir(argv[0]):
        print("usage: python3 -m nonos_elixir.select TESTDIR", file=sys.stderr)
        return 2
    print("\n".join(listing(argv[0])))
    return 0


if __name__ == "__main__":
    sys.exit(main())
