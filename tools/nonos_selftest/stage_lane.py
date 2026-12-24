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

"""The stage lane of ADR 0004: the selftest image sealed again with the
stage features, booted on several CPUs. Its attack capsule, spawn_proof and
the stage reaper are dev_only capsules, which no make lane signs or enrolls
(nonos-mk/capsule.mk), so the image is sealed in the copy, as that of the
capsule boot is, and never by make with the flake capsule set."""

import re

# Sealed by tools/nonos-dev-image --stage into an output of its own, so the
# selftest image of the capsule boot is the same whichever seal ran last.
IMAGE = "target/stage/selftest-dev/nonos.img"
# stage_kill and stage_parent_death of spawn_proof fail on one CPU online,
# and the kill points run on every CPU there is; 4 GiB is the top of the
# guest the lane is sized for, and the 8 GiB of the C3 bench is its own boot.
CPUS = 4
MEM = "4G"


def build_cmd():
    """The copy, its throwaway keys and the stage image (tools/nonos-dev-image)."""
    return ["python3", "tools/nonos-dev-image", "--profile", "selftest", "--stage"]


def boot_cmd(image, log):
    """The network is isolated, as that of the capsule boot: every attempt is
    judged by the answer of the kernel here, and none needs a peer. The
    machine is that of the IOMMU lane, as for every make lane boot."""
    return ["nix", "run", ".#qemu", "--", "--image", image, "--fresh", "--headless",
            "--smp", str(CPUS), "--mem", MEM, "--net", "isolated", "--serial", log,
            "--lane", "iommu=intel"]


# The stage reaper runs last: it waits for the attack capsule and
# spawn_proof to end, then up to 60 s for the installer
# (userland/capsule_stage_reaper/src/wait.rs). The boot waits for its final
# [ATTACK] line; a note that it tried nothing, or that the kill was refused,
# is its end too, so such a boot ends and the judge says why. The note
# before the kill is no end.
REAPER_END = (r"\[ATTACK\] stage-broker-kill "
              r"|\[ATTACK-NOTE\] stage-broker-kill: (?:.*nothing was tried|MkKill refused)")


def until():
    """The attack capsule ended, and the stage reaper after it."""
    return [r"\[ATTACK-FAULT\]", REAPER_END]


START = re.compile(r"\[ATTACK-START\] capsule pid \d+")
# What moves the lane: an attempt or a note, a line of spawn_proof, or a
# stage line of the kernel but the idle line, which a quiet machine prints.
MOVED = re.compile(r"^(?:\[ATTACK[^\]]*\]|NONOS spawn proof|\[STAGE\] (?!idle))[^\n]*", re.M)
BEFORE_START = 600
# stage-selfkill and stage-parent-kill each run 60 s, and stage-tail
# prints its seconds only once its 1000 stages end; this leaves room for
# one of them on four emulated CPUs.
BETWEEN = 900


class Stalled:
    """Why the stage boot has stopped moving, or None: no [ATTACK-START]
    BEFORE_START s after the first serial line, or nothing in MOVED for
    BETWEEN s, naming the last line that moved and the last of the serial."""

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
                        f"the last line of the serial log: {last_line(body)}")
            return None
        lines = MOVED.findall(body, started.start())
        if len(lines) != self.count:
            self.count, self.moved = len(lines), now
            return None
        if now - self.moved >= BETWEEN:
            return (f"the stage lane stalled: nothing new for {BETWEEN} s after {lines[-1]!r}; "
                    f"the last line of the serial log: {last_line(body)}")
        return None


def last_line(body):
    lines = [line for line in body.splitlines() if line.strip()]
    return repr(lines[-1][:200]) if lines else "none"
