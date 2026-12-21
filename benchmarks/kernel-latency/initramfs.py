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
