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


"""The three boots, as commands, each writing one serial log. No boot reads
or makes a key in this checkout: the image and the make lanes are built in
the copy tools/nonos-dev-image keeps under target/dev/tree, with the
throwaway keys it makes there (guard.py holds every boot to that)."""

import collections
import os
import re

from . import linux_lane, probe, startup

TREE = "target/dev/tree"
DEV_IMAGE = f"{TREE}/target/release/selftest-dev/nonos.img"

# log: the absolute path of its serial log. until: patterns that, once all are in
# the log, end the boot after `settle` seconds; with none the command ends by
# itself. cwd: where it runs. env: what it adds to the environment. fail: the
# log so far to why the boot cannot show its patterns any more, or None.
# build: what makes the image of the boot first, under the build bound, or None.
Boot = collections.namedtuple("Boot", "name cmd log until settle cwd env fail build", defaults=(None, None))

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
    """attack_cut_short first, for its exact reason, then a service of the
    base system that did not start (the boot runs on to its patterns with
    the desktop dark), then a dark screen once the desktop should be up
    (probe.py), then the stall."""
    looked = screen or (lambda body: None)
    return lambda body: attack_cut_short(body) or startup.refusal(body) or looked(body) or stalled(body)


def in_copy(root):
    """A make lane place and its signing key: those of the copy, never ours."""
    tree = os.path.join(root, TREE)
    # The STARK enrollment is proved once per input set into the checkout
    # cache (tools/zk_root_cache), so a rerun or another lane only verifies.
    return tree, {"NONOS_SIGNING_KEY": os.path.join(tree, ".keys/signing_key_v1.bin"),
                  "NONOS_ZK_CACHE": os.path.join(root, "target/zk-cache")}


def capsule(root, out, iommu):
    """The selftest image, the attack capsule last at boot. It runs on after
    the fault of the capsule, to show the kernel went on. One CPU: the kernel
    trap dump is several writes, which the line of another CPU could split.
    The network is isolated: every attempt is judged by the kernel answer
    on this machine, and none needs the internet. On a host with an uplink,
    nat let net.anon spend the one CPU fetching the whole anonymity
    directory, and the suite behind it ran out of time."""
    log = os.path.join(out, "capsule.log")
    cmd = ["nix", "run", ".#qemu", "--", "--image", os.path.join(root, DEV_IMAGE), "--fresh",
           "--headless", "--smp", "1", "--net", "isolated", "--serial", log,
           *(["--lane", "iommu=intel"] if iommu else [])]
    screen = probe.for_lane(root, out, "capsule")
    return Boot("capsule", cmd, log, [r"\[ATTACK-FAULT\]"], 30, root, {}, capsule_cannot_finish(Stalled(), screen))


# The development capsule set of the flake, the binaries the copy enrolled and the
# capsule boot runs. Given to make with :=, so make asks the flake once, when
# it starts, and every capsule takes its binary from the set
# (nonos-mk/capsule.mk, NONOS_CAPSULE_BINS) instead of a build of its own:
# the attest lane built libc-test and CPython from source, with the shell
# gcc and a libc-test checkout the machine may not have, and never booted.
CAPSULE_SET = "NONOS_CAPSULE_BINS:=$(shell nix build .#capsules-dev --no-link --print-out-paths)"

# A make lane builds a test image in the copy, whose loader root is the
# scratch one: the boot-root record is then signed by the copy scratch
# policy key, never taken from the committed release record (mk/00-config.mk).
TEST_IMAGE = "NONOS_TEST_IMAGE=1"


def attest(root, out):
    """The spawn gate against tampered trailers, make lane in the copy. Its
    image, with the STARK enrollment the variants of the probe are cut from, is
    built first under the build bound; the probe powers its QEMU off once
    its lines are written, and ATTEST_REFUSAL_BOUND (1800 s) only ends a boot
    that hangs. A fixed 240 s once ended a boot before init reached the probe."""
    log = os.path.join(out, "attest.log")
    lane = [CAPSULE_SET, TEST_IMAGE]
    cmd = ["make", "--no-print-directory", "nonos-mk-attest-refusal-run", f"ATTEST_REFUSAL_LOG={log}", *lane]
    build = ["make", "--no-print-directory", "nonos-mk-attest-refusal-image", *lane]
    return Boot("attest", cmd, log, [], 0, *in_copy(root), build=build)


def linux(root, out):
    """/bin/suite under the Linux personality (linux_lane.py)."""
    log = os.path.join(out, "linux.log")
    return Boot("linux", linux_lane.boot_cmd(log), log, linux_lane.until(), 10, *in_copy(root),
                linux_lane.Stalled(), linux_lane.build_cmd())


NAMES = ("capsule", "attest", "linux")


def plan(only, root, out, iommu=False):
    out = os.path.abspath(os.path.join(root, out))
    made = {"capsule": lambda: capsule(root, out, iommu), "attest": lambda: attest(root, out),
            "linux": lambda: linux(root, out)}
    return [made[n]() for n in (only or NAMES)]
