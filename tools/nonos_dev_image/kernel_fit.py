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

"""The kernel of an image against the size the bootloader takes. The
loader refuses a kernel file, or a span of PT_LOAD targets, past
MAX_KERNEL_SIZE (nonos-bootloader/src/loader/core/segment_check.rs:117,
loader/file/read.rs:41); an image of too many capsules builds for an hour
and then stops at boot, so the copy is held to it before it is handed
over. The kernel embeds the trust set of every capsule it ships, which the
throwaway seal writes, so it can be built only once the seal has run."""

import os
import re
import struct
import sys
from pathlib import Path

from . import paths

PT_LOAD = 1
LIMIT_SOURCE = "nonos-bootloader/src/loader/types/constants.rs"


def loader_limit(root):
    """MAX_KERNEL_SIZE of the bootloader in the tree at `root`."""
    m = re.search(r"MAX_KERNEL_SIZE: usize = ([0-9 *]+);", (Path(root) / LIMIT_SOURCE).read_text())
    if not m:
        sys.exit(f"nonos-dev-image: no MAX_KERNEL_SIZE in {LIMIT_SOURCE}")
    limit = 1
    for factor in m.group(1).split("*"):
        limit *= int(factor)
    return limit


def span(elf):
    """The bytes from the lowest PT_LOAD target to the highest end, as the
    loader measures them: the target is p_paddr, or p_vaddr when that is 0."""
    if len(elf) < 64 or elf[:4] != b"\x7fELF" or elf[4] != 2 or elf[5] != 1:
        sys.exit("nonos-dev-image: the kernel is not a 64-bit little-endian ELF")
    phoff = struct.unpack_from("<Q", elf, 0x20)[0]
    phentsize, phnum = struct.unpack_from("<HH", elf, 0x36)
    if phentsize < 56 or phoff + phnum * phentsize > len(elf):
        sys.exit(f"nonos-dev-image: kernel program headers out of the file: {phnum} at {phoff}")
    ends = []
    for i in range(phnum):
        kind, _, _, vaddr, paddr, _, memsz = struct.unpack_from("<IIQQQQQ", elf, phoff + i * phentsize)
        if kind == PT_LOAD:
            target = paddr or vaddr
            ends.append((target, target + memsz))
    if not ends:
        sys.exit("nonos-dev-image: the kernel has no PT_LOAD")
    return max(e for _, e in ends) - min(s for s, _ in ends)


def refusal(elf, limit):
    """Why the bootloader would refuse the kernel `elf`, or None."""
    if len(elf) > limit:
        return f"the kernel file is {len(elf)} bytes, past the {limit} the bootloader reads"
    loaded = span(elf)
    if loaded > limit:
        return f"the kernel loads {loaded} bytes, past the {limit} the bootloader takes"
    return None


HEAP_SOURCE = "src/memory/heap/constants.rs"
MIB = 1024 * 1024


def boot_heap(root):
    """SECOND_REGION_MIN of the kernel in the tree at `root`: the least heap
    the kernel carves from free memory at boot. The bootstrap heap is a
    static of the kernel, so its bytes are in the loaded segments already."""
    m = re.search(r"SECOND_REGION_MIN: usize = ([0-9 *]+);", (Path(root) / HEAP_SOURCE).read_text())
    if not m:
        sys.exit(f"nonos-dev-image: no SECOND_REGION_MIN in {HEAP_SOURCE}")
    heap = 1
    for factor in m.group(1).split("*"):
        heap *= int(factor)
    return heap


def least_memory(kernel, heap):
    """The least memory, in whole MiB, a machine needs to boot the kernel
    file `kernel`: the file the loader reads, the segments it loads beside
    the file, and the heap the kernel carves at boot."""
    return -(-(len(kernel) + span(kernel) + heap) // MIB)


# Where the seal writes <attr>/nonos.img in the copy, by default.
RELEASE = "target/release"


def sealed(attr, signing_key, toolchains=(), out=RELEASE):
    """Seal the copy for `attr` with its throwaway key, into `out` of the
    copy, then hold the kernel the seal built to the loader. Each toolchain
    tree is named from where the command was given, since the seal runs in
    the copy."""
    given = []
    for spec in toolchains:
        name, _, rest = spec.partition("=")
        tree, *parts = rest.split(",")
        tree = os.path.abspath(tree) if tree else tree
        given.append("--toolchain=" + ",".join([f"{name}={tree}"] + parts))
    where = [] if out == RELEASE else ["--out", out]
    paths.sh("nix", "run", ".#seal", "--", "--profile", attr, *given, *where, env={"SIGNING_KEY": signing_key})
    check(attr)


def check(attr):
    """Read the kernel of `attr` back from the store, built by the seal of
    the copy, and stop when the bootloader would refuse it."""
    out = paths.sh("nix", "build", f".#{attr}.kernel", "--out-link", paths.gcroot(f"{attr}.kernel"),
                   "--print-out-paths", capture=True)
    why = refusal((Path(out) / "nonos-kernel").read_bytes(), loader_limit(paths.TREE))
    if why:
        sys.exit(f"nonos-dev-image: {why}; carry fewer features, or split them over two images")
