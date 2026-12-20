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


"""The capsule boot ends before its patterns: the attack capsule ended by
the kernel before [ATTACK-DONE], a kernel panic, or a suite that stopped
moving. Each names why, so the report says where the boot stopped."""

import re

from . import startup
from .halt import fatal

START = re.compile(r"\[ATTACK-START\] capsule pid (\d+)")
DONE = "[ATTACK-DONE] capsule"
PANIC = re.compile(r"KERNEL PANIC|\[PANIC")


def attack_cut_short(body):
    """Why the capsule boot can no longer reach [ATTACK-FAULT], or None. The
    kernel ending the attack capsule itself ([CAP-KILL] for its pid) before
    [ATTACK-DONE] means every attempt after that one never runs: since
    kill-on-deny, a gated call the manifest of the capsule does not declare ends it
    instead of returning EPERM. A kernel panic ends every boot."""
    if PANIC.search(body):
        return "the kernel panicked; see the serial log"
    started = START.search(body)
    if not started:
        return None
    pid = started.group(1)
    kill = re.search(rf"\[CAP-KILL\] pid={pid} [^\n]*syscall=(\w+)", body[started.end():])
    if not kill:
        return None
    done = body.find(DONE, started.end())
    if done != -1 and done < started.end() + kill.start():
        return None
    return (f"the kernel ended the attack capsule (pid {pid}) at {kill.group(1)}, before "
            f"[ATTACK-DONE]: kill-on-deny ends it at its first gated attempt, so the "
            f"attempts after it never run and [ATTACK-FAULT] never comes")


ATTEMPT = re.compile(r"^\[ATTACK[^\]]*\][^\n]*", re.M)
# Under emulation on the CI host, attempts come at most seconds apart and the
# first a few seconds into the serial log; these leave forty-fold room.
BEFORE_START = 600
BETWEEN = 300


class Stalled:
    """Why the capsule boot has stopped moving, or None. The bound is the
    the whole budget of the boot; a suite stuck behind one phase used to sit in it for
    an hour and report every group after the phase as never attempted. This
    ends it at once instead, naming the last attempt seen and the last line of the serial, so the phase that held it is in the report."""

    def __init__(self, clock=None):
        import time
        self.clock = clock or time.monotonic
        self.first = None
        self.count = -1
        self.moved = None

    def __call__(self, body):
        now = self.clock()
        if not body:
            return None
        if self.first is None:
            self.first = now
        started = START.search(body)
        if not started:
            if now - self.first >= BEFORE_START:
                return (f"no [ATTACK-START] {BEFORE_START} s after the first serial line; "
                        f"the serial's last line: {last_line(body)}")
            return None
        attempts = ATTEMPT.findall(body, started.start())
        if len(attempts) != self.count:
            self.count, self.moved = len(attempts), now
            return None
        if now - self.moved >= BETWEEN:
            return (f"the attack suite stalled: nothing new for {BETWEEN} s after "
                    f"{attempts[-1]!r}; the serial's last line: {last_line(body)}")
        return None


def last_line(body):
    lines = [line for line in body.splitlines() if line.strip()]
    return repr(lines[-1][:200]) if lines else "none"


def capsule_cannot_finish(stalled, screen=None):
    """attack_cut_short first, for its exact reason, then a boot the kernel
    stopped (halt.py), then a service of the base system that did not start
    (the boot runs on to its patterns with the desktop dark), then a dark
    screen once the desktop should be up (probe.py), then the stall."""
    looked = screen or (lambda body: None)
    return lambda body: (attack_cut_short(body) or fatal(body) or startup.refusal(body) or looked(body)
                         or stalled(body))
