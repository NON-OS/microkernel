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


"""The boots, as commands, each writing one serial log. No boot reads
or makes a key in this checkout: the image and the make lanes are built in
the copy tools/nonos-dev-image keeps under target/dev/tree, with the
throwaway keys it makes there (guard.py holds every boot to that)."""

import collections
import os

from . import capsule_lane, halt, linux_lane, probe, stage_lane

TREE = "target/dev/tree"
DEV_IMAGE = f"{TREE}/target/release/selftest-dev/nonos.img"

# log: the absolute path of its serial log. until: patterns that, once all are in
# the log, end the boot after `settle` seconds; with none the command ends by
# itself. cwd: where it runs. env: what it adds to the environment. fail: the
# log so far to why the boot cannot show its patterns any more, or None.
# build: what makes the image of the boot first, under the build bound, or None;
# a tuple of commands builds it in parts, each under the bound (steps).
Boot = collections.namedtuple("Boot", "name cmd log until settle cwd env fail build", defaults=(None, None))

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
    return Boot("capsule", cmd, log, [r"\[ATTACK-FAULT\]"], 30, root, {}, capsule_lane.capsule_cannot_finish(capsule_lane.Stalled(), screen))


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
    that hangs; a boot the kernel halts ends at its [FATAL] line (halt.py).
    A fixed 240 s once ended a boot before init reached the probe."""
    log = os.path.join(out, "attest.log")
    lane = [CAPSULE_SET, TEST_IMAGE, ATTEST_ESP]
    # The boot target has no image prerequisite: the run target packs the
    # ESP again, inside the bound of the boot, after the build just did.
    cmd = ["make", "--no-print-directory", "nonos-mk-attest-refusal-boot", f"ATTEST_REFUSAL_LOG={log}",
           linux_lane.IOMMU, *lane]
    build = tuple(["make", "--no-print-directory", t, *lane] for t in ATTEST_PARTS)
    return Boot("attest", cmd, log, [], 0, *in_copy(root), fail=halt.fatal, build=build)


# The ESP of the attest lane, its own beside that of the Linux lane: QEMU
# boots it read-write, and the Linux build packs the shared one again with
# its own kernel.
ATTEST_ESP = "ESP_DIR=target/attest-refusal/esp"

# The build of the attest image in parts, each under the whole build bound:
# the refusal variants with the STARK enrollment they are cut from, the
# kernel, then the loader and the ESP. As one build the three ran into the
# bound together; each part is a make goal of its own, so a part finds the
# outputs of the one before it current.
ATTEST_PARTS = ("nonos-mk-attest-refusal-variants", "nonos-mk-attest-refusal-test",
                "nonos-mk-attest-refusal-image")


def steps(b):
    """The build commands of a boot, in order: none, one, or its parts."""
    if not b.build:
        return []
    return [b.build] if isinstance(b.build[0], str) else list(b.build)


def linux(root, out):
    """/bin/suite under the Linux personality (linux_lane.py)."""
    log = os.path.join(out, "linux.log")
    return Boot("linux", linux_lane.boot_cmd(log), log, linux_lane.until(), 10, *in_copy(root),
                linux_lane.Stalled(), linux_lane.build_cmd())


def stage(root, out):
    """The stage lane of ADR 0004 (stage_lane.py), sealed in the copy under
    the build bound before its boot."""
    log = os.path.join(out, "stage.log")
    cmd = stage_lane.boot_cmd(os.path.join(root, TREE, stage_lane.IMAGE), log)
    fail = capsule_lane.capsule_cannot_finish(stage_lane.Stalled(), probe.for_lane(root, out, "stage"))
    return Boot("stage", cmd, log, stage_lane.until(), 30, root, {}, fail, stage_lane.build_cmd())


# The selftest lanes whose machine has no IOMMU unless one is asked for, and
# why. Every other lane names one (test_lane_iommu.py): a test image confines
# device DMA, and on a machine with no unit its kernel stops at its first line.
WITHOUT_IOMMU = {
    "capsule": "the capsule boot runs on both machines: --iommu puts it behind the unit",
}


# The plan with no --only. The stage lane is asked for by name alone, as the
# attack suite judges it only when named (nonos-ci/attack_suite/rules.py).
NAMES = ("capsule", "attest", "linux")
CHOICES = NAMES + ("stage",)


def plan(only, root, out, iommu=False):
    out = os.path.abspath(os.path.join(root, out))
    made = {"capsule": lambda: capsule(root, out, iommu), "attest": lambda: attest(root, out),
            "linux": lambda: linux(root, out), "stage": lambda: stage(root, out)}
    return [made[n]() for n in (only or NAMES)]
