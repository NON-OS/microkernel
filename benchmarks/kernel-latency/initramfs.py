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
"""The initramfs of the Linux guest: /init, the latency program, and the
/dev/console it writes to (the kernel opens that node for init, so without
it the lines would go nowhere). A program linked against shared libraries
brings its loader and libraries, each at the path it names, since a build
machine may have no static C library to link with. Written here in the newc
form the kernel reads, every time and owner zero, so the same program gives
the same bytes."""

import os
import struct

CONSOLE = (5, 1)


def _entry(ino, name, mode, data=b"", rdev=(0, 0)):
    name_b = name.encode() + b"\0"
    fields = [ino, mode, 0, 0, 1, 0, len(data), 0, 0, rdev[0], rdev[1], len(name_b), 0]
    head = b"070701" + b"".join(b"%08X" % f for f in fields) + name_b
    head += b"\0" * (-len(head) % 4)
    return head + data + b"\0" * (-len(data) % 4)


def shared_libs(ldd_output):
    """The absolute paths a program loads, from what `ldd` printed for it:
    each `name => /path (addr)` and the bare `/path (addr)` of the loader.
    The vDSO the kernel maps has no file and is left out."""
    paths = []
    for line in ldd_output.splitlines():
        word = line.split("=>")[-1].strip().split(" (")[0].strip()
        if word.startswith("/") and word not in paths:
            paths.append(word)
    return paths


def interpreter(program):
    """The loader path the ELF `program` names in its PT_INTERP header, the
    path the kernel opens to start it, or None for a static program; any
file it cannot read as ELF64 raises ValueError. This,
    not the path `ldd` prints, is where the loader must sit: on a machine
    whose loader lives in a store, the two differ."""
    with open(program, "rb") as f:
        data = f.read()
    if len(data) < 64 or data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        raise ValueError(f"{program} is not a 64-bit little-endian ELF")
    phoff, = struct.unpack_from("<Q", data, 32)
    phentsize, phnum = struct.unpack_from("<HH", data, 54)
    if phnum and phentsize < 56:
        raise ValueError(f"{program}: program headers of {phentsize} bytes, not the 56 of ELF64")
    for i in range(phnum):
        at = phoff + i * phentsize
        if at + 56 > len(data):
            raise ValueError(f"{program}: program header {i} runs past the file")
        kind, = struct.unpack_from("<I", data, at)
        if kind == 3:
            off, _, _, size = struct.unpack_from("<QQQQ", data, at + 8)
            if off + size > len(data):
                raise ValueError(f"{program}: PT_INTERP runs past the file")
            return data[off:off + size].rstrip(b"\0").decode()
    return None


def needs(program, ldd_output):
    """Every file the guest must hold for `program` to start: the libraries
    `ldd` names, and the loader at the path the program itself names."""
    paths = shared_libs(ldd_output)
    loader = interpreter(program)
    if loader and loader not in paths:
        paths.append(loader)
    return paths


def _dirs(paths):
    """Every directory above `paths`, parents first, each once: the kernel
    unpacks an entry only into a directory an earlier entry made."""
    out = []
    for p in paths:
        parts = p.strip("/").split("/")[:-1]
        for i in range(1, len(parts) + 1):
            d = "/".join(parts[:i])
            if d not in out:
                out.append(d)
    return out


def build(program, out, libs=(), extra=()):
    """Write the initramfs holding `program` as /init, each of `libs` at its
    own path, and each (name, path) of `extra` at /name, to `out`."""
    with open(program, "rb") as f:
        init = f.read()
    entries = [_entry(1, "dev", 0o040755),
               _entry(2, "dev/console", 0o020600, rdev=CONSOLE),
               _entry(3, "init", 0o100755, init)]
    ino = 4
    for d in _dirs(libs):
        entries.append(_entry(ino, d, 0o040755))
        ino += 1
    files = [(lib.lstrip("/"), lib) for lib in libs] + list(extra)
    for name, path in files:
        with open(os.path.realpath(path), "rb") as f:
            entries.append(_entry(ino, name, 0o100755, f.read()))
        ino += 1
    blob = b"".join(entries) + _entry(0, "TRAILER!!!", 0)
    with open(out, "wb") as f:
        f.write(blob)
    return os.path.getsize(out)
