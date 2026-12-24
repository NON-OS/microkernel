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

"""The signed root of the boot aggregate a release kernel checks
(docs/security/boot-aggregate.md). A release kernel is built with
nonos-boot-aggregate; between building it and enrolling it the seal writes the
bytes the trust anchor signs, and installs the two detached signatures into
the kernel ELF, or stops and says how to make them. So a release seal never
writes a kernel that refuses its own aggregate at boot."""

import os
import shutil
import sys

from . import keys

MANIFEST = f"{keys.TRUST}/keys/key-manifest.json"
BYTES, ED25519, MLDSA65 = "aggregate-root.bytes", "aggregate-root.ed25519.sig", "aggregate-root.mldsa65.sig"
BUILT = "kernel.built.elf"


def carries(cfg):
    """Whether the kernel of `cfg` checks a signed root: a release kernel with the aggregate."""
    return "nonos-release" in cfg["enabled"] and "nonos-boot-aggregate" in cfg["enabled"]


def require(cfg):
    """A release kernel is built to check a signed aggregate root."""
    if cfg["release"] and "nonos-boot-aggregate" not in cfg["enabled"]:
        sys.exit(f"  profile {cfg['profile']} builds its release kernel without nonos-boot-aggregate, so it would "
                 "check no signed aggregate root; a release is sealed only with it (tools/nix/config.nix)")


def install(step, tools, kernel_out, elf, work, cfg):
    """Install the signed root into `elf` before it is enrolled and signed;
    the copy as built is kept for the second build to compare (built)."""
    built = os.path.join(work, BUILT)
    if os.path.lexists(built):
        os.remove(built)
    if not carries(cfg):
        return
    root = os.path.join(kernel_out, "aggregate.root")
    if not os.path.isfile(root):
        sys.exit(f"  {kernel_out} names no aggregate.root: the kernel was not built with its boot aggregate")
    sigs = os.path.join(os.path.dirname(work), "aggregate-root")
    os.makedirs(sigs, exist_ok=True)
    shutil.copyfile(elf, built)
    record, ed, ml = (os.path.join(sigs, n) for n in (BYTES, ED25519, MLDSA65))
    step.run(tools.enroll, "aggregate-root", "bytes", kernel_out, keys.TRUST, elf, record)
    if not (os.path.isfile(ed) and os.path.isfile(ml)):
        prefix = os.path.join(sigs, "aggregate-root")
        sys.exit(f"  the signed aggregate root is missing: sign {record} with the trust anchor "
                 f"(nonos-stark-enroll aggregate-root sign {record} {keys.TA_SEEDS['ed25519']} "
                 f"{keys.TA_SEEDS['mldsa65']} {prefix}) and seal again")
    step.run(tools.enroll, "aggregate-root", "install", kernel_out, keys.TRUST, elf, record, ed, ml,
             "--release", MANIFEST)


def built(elf):
    """The kernel as nix built it, before its slot was signed: what a second
    build of the tree gives (verify.reproduced)."""
    copy = os.path.join(os.path.dirname(elf), BUILT)
    return copy if os.path.isfile(copy) else elf
