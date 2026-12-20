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
"""The frames a tool the kernel starts takes, against the bounds that hold
it. A tool is linked into a development kernel and never passes through
read_blob, so ELF_MAX does not bound it: the loader refuses an image whose
PT_LOADs span more than IMAGE_PAGES_MAX pages, and the boot slot reads a
kernel file of at most MAX_KERNEL_FILE bytes, which holds the tool whole
(adr/0006-clang-lld-image-bound.md)."""

import struct
from pathlib import Path

from .size import product

PAGES = "src/elf/loader/core/image_pages.rs"
PAGES_CONST = r"pub\(crate\) const IMAGE_PAGES_MAX: u64 = ([0-9_ *]+);"
FILE = "src/security/boot/slots/read.rs"
FILE_CONST = r"const MAX_KERNEL_FILE: u64 = ([0-9_ *]+);"
PAGE = 4096
PT_LOAD = 1


def pages_max(root):
    """IMAGE_PAGES_MAX, as image_pages.rs under `root` writes it."""
    return product(root, PAGES, PAGES_CONST)


def file_max(root):
    """MAX_KERNEL_FILE in bytes, as read.rs under `root` writes it."""
    return product(root, FILE, FILE_CONST)


def load_pages(path):
    """The pages the loader maps for the ELF at `path`: each PT_LOAD from
    the page of its first byte through the page of its last, summed as
    map_image.rs sums them."""
    with open(path, "rb") as f:
        head = f.read(64)
        if len(head) < 64 or head[:4] != b"\x7fELF" or head[4:6] != b"\x02\x01":
            raise SystemExit(f"{path}: not a 64-bit little-endian ELF")
        (phoff,) = struct.unpack_from("<Q", head, 32)
        entsize, count = struct.unpack_from("<HH", head, 54)
        if entsize < 56:
            raise SystemExit(f"{path}: program header of {entsize} bytes")
        f.seek(phoff)
        table = f.read(entsize * count)
    if len(table) < entsize * count:
        raise SystemExit(f"{path}: the program headers end past the file")
    pages = 0
    for at in range(0, entsize * count, entsize):
        (kind,) = struct.unpack_from("<I", table, at)
        (vaddr,) = struct.unpack_from("<Q", table, at + 16)
        (memsz,) = struct.unpack_from("<Q", table, at + 40)
        if kind == PT_LOAD and memsz:
            pages += -(-(vaddr + memsz) // PAGE) - vaddr // PAGE
    return pages


def lines(tools, root):
    """One line per (name, path) of a tool, its pages and bytes against
    both bounds, and whether any was over. With no tool the bounds are not
    read: the cc-test build measures programs alone, and its source holds
    neither image_pages.rs nor read.rs."""
    if not tools:
        return [], False
    pmax, fmax = pages_max(root), file_max(root)
    out, over = [], False
    for name, path in tools:
        pages, size = load_pages(path), Path(path).stat().st_size
        fits = pages <= pmax and size <= fmax
        over = over or not fits
        word = "within" if fits else "over"
        out.append(f"{name} {pages} pages of PT_LOAD and {size} bytes stripped, {word} the "
                   f"{pmax} of IMAGE_PAGES_MAX and the {fmax} of MAX_KERNEL_FILE")
    return out, over
