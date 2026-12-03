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

TREE = "target/dev/tree"
DEV_IMAGE = f"{TREE}/target/release/selftest-dev/nonos.img"

# log: its serial log's absolute path. until: patterns that, once all are in
# the log, end the boot after `settle` seconds; with none the command ends by
# itself. cwd: where it runs. env: what it adds to the environment. fail: the
# log so far to why the boot cannot show its patterns any more, or None.
Boot = collections.namedtuple("Boot", "name cmd log until settle cwd env fail", defaults=(None,))

START = re.compile(r"\[ATTACK-START\] capsule pid (\d+)")
DONE = "[ATTACK-DONE] capsule"
PANIC = re.compile(r"KERNEL PANIC|\[PANIC")


def attack_cut_short(body):
    """Why the capsule boot can no longer reach [ATTACK-FAULT], or None. The
    kernel ending the attack capsule itself ([CAP-KILL] for its pid) before
    [ATTACK-DONE] means every attempt after that one never runs: since
    kill-on-deny, a gated call the capsule's manifest does not declare ends it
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


def in_copy(root):
    """A make lane's place and its signing key: the copy's, never ours."""
    tree = os.path.join(root, TREE)
    return tree, {"NONOS_SIGNING_KEY": os.path.join(tree, ".keys/signing_key_v1.bin")}


def capsule(root, out, iommu):
    """The selftest image, the attack capsule last at boot. It runs on after
    the capsule's fault, to show the kernel went on. One CPU: the kernel's
    trap dump is several writes, which another CPU's line could split.
    The network is isolated: every attempt is judged by the kernel's answer
    on this machine, and none needs the internet. On a host with an uplink,
    nat let net.anon spend the one CPU fetching the whole anonymity
    directory, and the suite behind it ran out of time."""
    log = os.path.join(out, "capsule.log")
    cmd = ["nix", "run", ".#qemu", "--", "--image", os.path.join(root, DEV_IMAGE), "--fresh",
           "--headless", "--smp", "1", "--net", "isolated", "--serial", log,
           *(["--lane", "iommu=intel"] if iommu else [])]
    return Boot("capsule", cmd, log, [r"\[ATTACK-FAULT\]"], 30, root, {}, attack_cut_short)


def attest(root, out):
    """The spawn gate against tampered trailers, make's lane in the copy; it
    stops its QEMU at 240 s."""
    log = os.path.join(out, "attest.log")
    cmd = ["make", "--no-print-directory", "nonos-mk-attest-refusal-run", f"ATTEST_REFUSAL_LOG={log}"]
    return Boot("attest", cmd, log, [], 0, *in_copy(root))


def linux(root, out):
    """/bin/suite under the Linux personality, make's lane in the copy."""
    log = os.path.join(out, "linux.log")
    cmd = ["make", "--no-print-directory", "nonos-mk-run-serial-log", "NONOS_DEV=1",
           "NONOS_LINUX_GUESTS=1", "LINUX_GUEST_SET=suite", f"QEMU_SERIAL_LOG={log}"]
    until = [rf"\[ATTACK\] {a} " for a in ("linux-fs-escape", "linux-foreign-memory", "linux-raw-syscall")]
    return Boot("linux", cmd, log, until, 10, *in_copy(root))


NAMES = ("capsule", "attest", "linux")


def plan(only, root, out, iommu=False):
    out = os.path.abspath(os.path.join(root, out))
    made = {"capsule": lambda: capsule(root, out, iommu), "attest": lambda: attest(root, out),
            "linux": lambda: linux(root, out)}
    return [made[n]() for n in (only or NAMES)]
