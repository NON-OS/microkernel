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
"""What the file service answers about paths, over a directory of this
host that stands for the store: stat, list and the total of a tree. The
rules particular to the service are kept: a listing is every name that
starts with a prefix, the whole tree below a directory, capped at 64 KiB
with the names past it left out, a total stops at 20000 names and says so,
and /capsules is read-only."""

import os
import struct

from . import wire

MAX_LIST = 65536
MAX_NODES = 20000  # the walk of a total, dirstat.rs DIRSTAT_MAX_NODES
READ_ONLY = ("/capsules", "/etc/nonos-recon", "/pkg")


def read_only(path):
    return any(path == r or path.startswith(r + "/") for r in READ_ONLY)


def status(err):
    """The status the service gives for a host error."""
    table = {2: wire.ENOENT, 13: wire.EACCES, 17: wire.EEXIST, 20: wire.ENOTDIR,
             21: wire.EISDIR, 28: wire.ENOSPC, 39: wire.ENOTEMPTY}
    return table.get(err.errno, wire.EIO)


class Paths:
    def __init__(self, root, note):
        self.root, self.note = os.path.realpath(root), note

    def host(self, path):
        return self.root + path

    def stat(self, path):
        st = os.stat(self.host(path))
        is_dir = os.path.isdir(self.host(path))
        writable = bool(st.st_mode & 0o200) and not read_only(path)
        flags = (1 if is_dir else 0) | (2 if writable else 0)
        ms = int(st.st_mtime * 1000)
        mode = st.st_mode & (0o777 if writable else 0o555)
        size = 0 if is_dir else st.st_size
        return struct.pack("<QIQQQQI", size, flags, ms, int(st.st_atime * 1000), ms, st.st_ino, mode)

    def list(self, prefix):
        """Every name that starts with prefix, a directory with a "/" after
        it, in the bytes one reply carries."""
        out, dropped = bytearray(), 0
        for name in self.names(prefix):
            raw = name.encode()
            if len(raw) > 255 or len(out) + 1 + len(raw) > MAX_LIST:
                dropped += 1
                continue
            out += bytes([len(raw)]) + raw
        if dropped:
            self.note(f"listing {prefix}: {dropped} names past the 64 KiB reply are left out")
        return bytes(out)

    def names(self, prefix, at=None):
        """The names that start with prefix, each directory before what it
        holds."""
        at = at or os.path.dirname(prefix.rstrip("/")) or "/"
        try:
            entries = sorted(os.scandir(self.host(at)), key=lambda e: e.name)
        except OSError:
            return
        for e in entries:
            name = at.rstrip("/") + "/" + e.name
            if not name.startswith(prefix):
                continue
            if e.is_dir(follow_symlinks=False):
                yield name + "/"
                yield from self.names(prefix, name)
            else:
                yield name

    def dirstat(self, prefix):
        """The files, directories and file bytes below the directory prefix
        names, and whether the walk stopped at MAX_NODES before the end."""
        files = dirs = size = 0
        for at, dnames, fnames in os.walk(self.host(prefix.rstrip("/"))):
            for name, is_dir in [(d, True) for d in dnames] + [(f, False) for f in fnames]:
                if files + dirs >= MAX_NODES:
                    return struct.pack("<IIQI", files, dirs, size, 1)
                if is_dir:
                    dirs += 1
                else:
                    files, size = files + 1, size + os.lstat(os.path.join(at, name)).st_size
        return struct.pack("<IIQI", files, dirs, size, 0)
