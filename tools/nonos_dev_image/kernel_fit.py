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

from . import kernel_stack, paths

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


# What the loader checks before the handoff: what the system takes once the
# kernel runs, beside the heap the kernel carves (room/need.rs).
NEED_SOURCE = "nonos-bootloader/src/loader/room/need.rs"

# What the firmware and the loader itself hold, beside the kernel, its
# segments and the two copies the loader hands over. On the boot of the row
# acpi-small on 832 MiB, test image at 53a67dd4d8, the kernel took the
# allocator with 17 MiB free, its file of 333790807 bytes and its segments
# of 444458032 bytes in place, and neither copy made: 832 - 17 - 742.2, to
# the whole MiB above, since the free figure is rounded down.
FIRMWARE_MIB = 73

# The store as the loader copies it (nonos-bootloader/src/loader/file/store_copy.rs).
STORE_AT = 256 * 512
PLAN_AT = 245_760 * 512
STORE_MAGIC = b"NONOSTR1"
STORE_HEAD = 32 + 128 * 512
PAGE = 4096


def need(root):
    """SYSTEM_MIB, HEAP_MIN_MIB and HEAP_MAX_MIB of the loader in the tree at
    `root`: what the system takes once the kernel runs, and the bounds of
    the heap it carves, an eighth of memory."""
    text = (Path(root) / NEED_SOURCE).read_text()
    found = []
    for name in ("SYSTEM_MIB", "HEAP_MIN_MIB", "HEAP_MAX_MIB"):
        m = re.search(rf"pub const {name}: u64 = ([0-9_]+);", text)
        if not m:
            sys.exit(f"nonos-dev-image: no {name} in {NEED_SOURCE}")
        found.append(int(m.group(1).replace("_", "")))
    return tuple(found)


def store_copy(head):
    """The bytes of the pages the loader copies the store into, from the
    store's header and table of contents `head` (STORE_HEAD bytes from
    STORE_AT): to the end of the last entry named, whole pages; 0 when
    `head` is no store, or names a byte the loader refuses."""
    if len(head) < STORE_HEAD or head[:8] != STORE_MAGIC:
        return 0
    count = struct.unpack_from("<I", head, 12)[0]
    if count > 512:
        return 0
    end = STORE_HEAD
    for i in range(count):
        offset, length = struct.unpack_from("<QQ", head, 32 + i * 128 + 96)
        if offset < STORE_AT or offset + length > PLAN_AT:
            return 0
        end = max(end, offset + length - STORE_AT)
    return -(-end // PAGE) * PAGE


def held(kernel, loader, head):
    """The bytes in place once the loader is done: the firmware and the
    loader, the kernel file `kernel` and the segments it loads, the copy
    of the loader `loader` and that of the store whose head is `head`."""
    return FIRMWARE_MIB * MIB + len(kernel) + span(kernel) + len(loader) + store_copy(head)


def least_memory(held_bytes, system, heap_min, heap_max):
    """The least memory, in whole MiB, a machine starts the system in, as
    the loader counts it before the handoff (room/need.rs): `held_bytes`
    in place, then the `system` MiB the services take and the heap the
    kernel carves, an eighth of memory between `heap_min` and `heap_max`."""
    held_mib = -(-held_bytes // MIB)
    least = held_mib + system + heap_min
    while least - held_mib < system + min(max(least // 8, heap_min), heap_max):
        least += 1
    return least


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
    built = paths.on_disk(out) / "nonos-kernel"
    why = refusal(built.read_bytes(), loader_limit(paths.TREE))
    if why:
        sys.exit(f"nonos-dev-image: {why}; carry fewer features, or split them over two images")
    # Every syscall against the task's kernel stack, with the
    # deepest interrupt on top (kernel_stack.py).
    kernel, stack = kernel_stack.read(built), kernel_stack.stack_of(paths.TREE)
    print("\n".join("nonos-dev-image: " + line for line in kernel_stack.say(kernel, stack)))
    why = kernel_stack.refusal(kernel, stack)
    if why:
        sys.exit(f"nonos-dev-image: {why}; take its large values off the kernel stack")
