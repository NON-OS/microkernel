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
"""The path operations of the file service that change the store: mkdir,
unlink, rmdir, rename, truncate, chmod and the times. A rename onto a name
that is taken is refused unless the request asks to replace it, no
operation moves anything under a read-only tree, and a name made or a file
grown is held to what the store lets its clients keep (budget.py)."""

import os
import struct

from . import wire
from .paths import read_only

TIME_OMIT = (1 << 64) - 1


class Changes:
    def __init__(self, paths, budget):
        self.host, self.budget = paths.host, budget

    def mkdir(self, owner, path, rest):
        """One directory, or with the parents byte every one that is not
        there yet; each is a name its maker holds."""
        new, at = [], self.host(path)
        while rest[:1] == b"\x01" and not os.path.lexists(os.path.dirname(at)):
            at = os.path.dirname(at)
            new.append(at)
        if not os.path.lexists(self.host(path)):
            new.append(self.host(path))
        if new and os.path.isdir(os.path.dirname(min(new))) and not self.budget.may_name(owner, len(new)):
            return wire.ENOSPC
        if rest[:1] == b"\x01":
            os.makedirs(self.host(path), exist_ok=True)
        else:
            os.mkdir(self.host(path))
        for made in new:
            self.budget.named(os.stat(made).st_ino, owner)
        return 0

    def remove(self, path, how):
        ino = os.lstat(self.host(path)).st_ino
        how(self.host(path))
        self.budget.dropped(ino)

    def rename(self, old, rest):
        named = wire.path(rest)
        new = named and wire.normal(named[0])
        if not new:
            return wire.EINVAL
        if read_only(new):
            return wire.EACCES
        # The replace byte moves a file onto a file; a directory on either
        # side of an existing destination is refused with or without it.
        dirs = os.path.isdir(self.host(old)) or os.path.isdir(self.host(new))
        if os.path.lexists(self.host(new)) and (named[1][:1] != b"\x01" or dirs):
            return wire.EEXIST
        gone = os.lstat(self.host(new)).st_ino if os.path.lexists(self.host(new)) else None
        os.rename(self.host(old), self.host(new))
        self.budget.dropped(gone)
        return 0

    def settimes(self, path, rest):
        if len(rest) < 16:
            return wire.EINVAL
        atime, mtime = struct.unpack_from("<QQ", rest)
        st = os.stat(self.host(path))
        a = st.st_atime_ns if atime == TIME_OMIT else atime * 1_000_000
        m = st.st_mtime_ns if mtime == TIME_OMIT else mtime * 1_000_000
        os.utime(self.host(path), ns=(a, m))
        return 0

    def change(self, op, owner, path, rest):
        """A path operation of process owner that changes the store; its
        status."""
        if read_only(path):
            return wire.EACCES
        if op == wire.MKDIR:
            return self.mkdir(owner, path, rest)
        elif op == wire.UNLINK:
            if os.path.isdir(self.host(path)):
                return wire.EISDIR
            self.remove(path, os.unlink)
        elif op == wire.RMDIR:
            self.remove(path, os.rmdir)
        elif op == wire.RENAME:
            return self.rename(path, rest)
        elif op == wire.TRUNCATE and len(rest) >= 8:
            size = struct.unpack_from("<Q", rest)[0]
            if not self.budget.resize(os.stat(self.host(path)).st_ino, size):
                return wire.ENOSPC
            os.truncate(self.host(path), size)
        elif op == wire.CHMOD and len(rest) >= 2:
            os.chmod(self.host(path), struct.unpack_from("<H", rest)[0] & 0o777)
        elif op == wire.SETTIMES:
            return self.settimes(path, rest)
        else:
            return wire.EINVAL
        return 0
