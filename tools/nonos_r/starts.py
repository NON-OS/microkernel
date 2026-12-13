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
"""The programs one process of the Linux reference started, read from its
trace (strace -f -s 256 -e trace=clone,clone3,fork,vfork,execve,execveat),
held to the starts the port of R (userland/nonos_r/proc.c) makes on Linux.

    python3 -m nonos_r.starts TRACE ALLOWED [WHICH]

A start is a successful exec of any process but the first exec of the
traced program, or a process made by clone, clone3, fork or vfork (no
thread) that never ran a program. ALLOWED holds one argument vector a
line as a JSON array, @WHICH@ standing for the which program configure
found. Prints each start not allowed and exits 1 when there is one."""

import json
import re
import sys

CALL = re.compile(r"^(\d+)\s+(?:(clone3?|fork|vfork|execveat|execve)\((.*?)(?:\)\s+=\s+(-?\d+).*|<unfinished \.\.\.>)"
                  r"|<\.\.\. (clone3?|fork|vfork|execveat|execve) resumed>.*\)\s+=\s+(-?\d+))")
STRING = re.compile(r'"((?:[^"\\]|\\.)*)"(\.\.\.)?')


def argv(args):
    """The argument vector of an exec call, as strace printed it."""
    at = args.index("[")
    end, depth = at, 0
    for end, ch in enumerate(args[at:], at):
        depth += ch == "[" and 1 or ch == "]" and -1 or 0
        if depth == 0:
            break
    out = []
    for m in STRING.finditer(args[at:end]):
        text = m.group(1).encode().decode("unicode_escape")
        out.append(text + ("..." if m.group(2) else ""))
    return out


def starts(trace):
    """[(pid, argv)] of every exec that succeeded, and the pids of the
    processes clone, fork or vfork made, in the order of the trace."""
    execs, made, pending = [], [], {}
    for line in trace.splitlines():
        m = CALL.match(line)
        if not m:
            continue
        pid = int(m.group(1))
        call, args, result = m.group(2), m.group(3), m.group(4)
        if call is None:
            call, args, result = m.group(5), pending.pop((pid, m.group(5)), ""), m.group(6)
        elif result is None:
            pending[(pid, call)] = args
            continue
        if call.startswith("exec") and result == "0":
            execs.append((pid, argv(args)))
        elif not call.startswith("exec") and int(result) > 0 and "CLONE_THREAD" not in args:
            made.append(int(result))
    return execs, made


def refused(trace, allowed):
    """Each start of TRACE that ALLOWED does not hold, as text."""
    execs, made = starts(trace)
    out = [f"{pid} {json.dumps(a)}" for pid, a in execs[1:] if a not in allowed]
    ran = {pid for pid, _ in execs}
    out += [f"{pid} ran no program (a fork)" for pid in made if pid not in ran]
    return out


def read_allowed(text, which):
    lines = [ln for ln in text.splitlines() if ln.strip() and not ln.startswith("#")]
    return [[w.replace("@WHICH@", which) for w in json.loads(ln)] for ln in lines]


def main(argv_=None):
    a = sys.argv[1:] if argv_ is None else argv_
    if len(a) not in (2, 3):
        print(__doc__.split("\n\n")[1], file=sys.stderr)
        return 2
    with open(a[0], encoding="utf-8", errors="replace") as f:
        trace = f.read()
    with open(a[1], encoding="utf-8") as f:
        allowed = read_allowed(f.read(), a[2] if len(a) == 3 else "which")
    bad = refused(trace, allowed)
    for b in bad:
        print(b)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
