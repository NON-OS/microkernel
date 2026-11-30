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

"""The attempts the kernel answers by ending the attacker: a call outside
its signed manifest is not EPERM but SIGSYS, so each is made by a process of
its own (userland/capsule_attack/src/gate.rs), which says what it tries and
is ended. Its verdict is judged here, as the fault's is, from the kernel's
line: the [CAP-KILL] for that pid at that call, before the next attempt."""

import re

from .kernel_lines import ATTEMPT

GATE = re.compile(r"\[ATTACK-GATE\] pid (\d+) tries ([a-z0-9-]+): ([^\n]*?), (Mk[A-Za-z0-9]+)\s*$")
KILL = re.compile(r"\[CAP-KILL\] pid=(\d+) capsule=\S+ syscall=(Mk[A-Za-z0-9]+)\(")
ANSWER = re.compile(r"\[ATTACK\] [a-z0-9-]+ (?:refused|ESCAPED):")


def gate_lines(lines):
    """The attack line each gate earns, with the kernel line it rests on.
    A gate the kernel let return prints its own verdict, judged as any
    other; one with neither a kill nor a verdict of its own escaped."""
    out = []
    for i, line in enumerate(lines):
        m = GATE.search(line)
        if not m:
            continue
        pid, name, what, call = int(m.group(1)), m.group(2), m.group(3), m.group(4)
        rest = lines[i + 1:]
        end = next((j for j, l in enumerate(rest) if ATTEMPT.search(l)), len(rest))
        window = rest[:end]
        kills = [(k, l) for l in window if (k := KILL.search(l)) and int(k.group(1)) == pid]
        if kills:
            k, l = kills[0]
            if k.group(2) == call:
                verdict = f"[ATTACK] {name} refused: {what}, {call} killed by the kernel (SIGSYS)"
            else:
                verdict = f"[ATTACK] {name} ESCAPED: {what}, {call}: the kernel ended pid {pid} at {k.group(2)} instead"
            out.append((verdict, l.strip()))
        elif not (end < len(rest) and ANSWER.search(rest[end])):
            out.append((f"[ATTACK] {name} ESCAPED: {what}, {call}: pid {pid} was neither ended nor answered", None))
    return out
