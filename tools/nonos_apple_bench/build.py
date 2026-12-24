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
"""The boot object of a bench run, made as the release one is, but for the
patches of sysreg.py and scratch keys.

Order is the point: the kernel is patched before it is enrolled and signed,
and the stage, as ELF and as raw image, before it is enrolled. A stage
patched after that measures otherwise than its record says, and the kernel
refuses it with code 4.
"""

import os
import re
import subprocess
from pathlib import Path

from . import elf, sysreg

TREE = Path(__file__).resolve().parents[2]
STAGE = "nonos-apple-stage1"
STAGE_TARGET = "aarch64-unknown-none-softfloat/release/nonos-apple-stage1"
KERNEL = "target/aarch64-nonos/release/nonos-kernel"
PREMMU = "tools/nonos-apple-premmu"


class Shell:
    """Runs each command in the tree and stops at the first that fails, its
    output kept in `log` and its end shown."""

    def __init__(self, tree, log):
        self.tree, self.log = tree, log

    def __call__(self, argv, env=None, cwd="."):
        argv = [str(a) for a in argv]
        done = subprocess.run(argv, cwd=self.tree / cwd, env={**os.environ, **(env or {})}, text=True,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=False)
        with open(self.log, "a") as f:
            f.write(f"$ {' '.join(argv)}\n{done.stdout}")
        if done.returncode:
            tail = "\n".join(done.stdout.splitlines()[-20:])
            raise SystemExit(f"apple-bench: {argv[0]} ended with {done.returncode}\n{tail}")
        return done.stdout


def patch_file(source, target, patch):
    image = bytearray(source.read_bytes())
    done = patch(image)
    target.write_bytes(image)
    return len(done)


def patch_stage(source_elf, source_raw, target_elf, target_raw):
    """Both forms of the stage patched, by the same count: the raw image is
    what runs, and the ELF says where its measurement ends."""
    in_elf = patch_file(source_elf, target_elf, elf.patch)
    in_raw = patch_file(source_raw, target_raw, lambda image: sysreg.patch(image, [(0, len(image))]))
    if in_elf != in_raw:
        raise sysreg.PatchError(f"{in_elf} patches in the stage ELF, {in_raw} in the raw stage")
    return in_raw


def kernel(sh, tools, keys, work, desktop=False):
    """The kernel, its log on the panel, patched, enrolled and signed. The
    desktop takes the panel from the log, so its kernel is built with no
    NONOS_FBCONSOLE at all: set to anything, it draws marks over the desktop."""
    on_panel = {} if desktop else {"NONOS_FBCONSOLE": "1"}
    sh(["make", "nonos-mk-arm-gui" if desktop else "nonos-mk-arm", f"SIGNING_KEY={keys.ed25519}"],
       env={**on_panel, "NONOS_DEVICE_POLICY_PUBKEY": str(keys.policy_pub)})
    built = sh.tree / KERNEL
    sh(["python3", "-I", f"{PREMMU}/nonos_apple_premmu.py", built, "--accept", f"{PREMMU}/accept.txt"])
    count = patch_file(built, work / "kernel.elf", elf.patch)
    enroll = {"NONOS_ENROLL_KEY": str(keys.enroll)}
    sh([tools.enroll, "kernel", work / "kernel.elf", work / "kernel-root.bin", work / "kernel-trailer.bin"], enroll)
    said = sh([tools.sign, "--key", keys.ed25519, "--mldsa65-key", keys.mldsa65, "--mldsa65-pub", keys.mldsa65_pub,
               "--rollback-index", "0", "--verify", "--input", work / "kernel.elf",
               "--output", work / "kernel-signed.bin"])
    public = re.search(r"^Public Key \(hex\): ([0-9a-f]{64})$", said, re.M)
    if public is None:
        raise SystemExit("apple-bench: sign-kernel names no public key")
    keys.ed25519_pub.write_bytes(bytes.fromhex(public[1]))
    sh([tools.embed, "--input", work / "kernel-signed.bin", "--output", work / "kernel-attested.bin",
        "--proof-file", work / "kernel-trailer.bin"])
    return count


def stage(sh, tools, keys, work):
    """The stage that trusts that kernel, patched, then enrolled, and the
    boot-root record for the root that gives."""
    sh(["cargo", "build", "--release", "--locked", "--target-dir", "target/bench"], cwd=STAGE, env={
        "NONOS_TRUST_ANCHOR_PUBKEY": str(keys.ed25519_pub), "NONOS_MLDSA65_PUBKEY": str(keys.mldsa65_pub),
        "NONOS_KERNEL_ATTEST_ROOT": str(work / "kernel-root.bin"), "NONOS_APPLE_ROLLBACK_FLOOR": "0"})
    built = sh.tree / STAGE / "target/bench" / STAGE_TARGET
    sh([tools.objcopy, "-O", "binary", built, work / "stage-built.bin"])
    count = patch_stage(built, work / "stage-built.bin", work / "stage.elf", work / "stage.bin")
    sh([tools.enroll, "apple-stage1", work / "stage.elf", work / "stage.bin", work / "stage-root.bin",
        work / "stage-trailer.bin"], {"NONOS_ENROLL_KEY": str(keys.enroll)})
    sh(["python3", "tools/nonos-policy-approve", "boot-root", "--root", work / "stage-root.bin", "--epoch", "1",
        "--key", keys.policy, "--out", work / "record.bin"])
    return count


def boot_object(sh, tools, keys, work, desktop=False):
    """Kernel, stage and the evidence of the stage, as one raw object."""
    counts = kernel(sh, tools, keys, work, desktop), stage(sh, tools, keys, work)
    out = work / "bench.bin"
    sh([tools.object, "--stage-raw", work / "stage.bin", "--stage-elf", work / "stage.elf",
        "--kernel", work / "kernel-attested.bin", "--ed25519-pub", keys.ed25519_pub,
        "--mldsa65-pub", keys.mldsa65_pub, "--attest-root", work / "kernel-root.bin",
        "--stage-trailer", work / "stage-trailer.bin", "--boot-record", work / "record.bin",
        "--floor", "0", "--output", out])
    return out, counts
