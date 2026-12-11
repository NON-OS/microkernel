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
"""The open files of the file service: a handle belongs to the process
that opened it, holds a shared or exclusive lock against the other handles
of its file, and is closed when its process ends. A process opens and
names no more than the store lets it (budget.py)."""

import os
import struct

from . import wire
from .paths import read_only

CREATE, TRUNC, APPEND, EXCL, WANT_WRITE = 1, 2, 4, 8, 16
UNLOCKED, SHARED, EXCLUSIVE = 0, 1, 2


class Handle:
    def __init__(self, owner, fd, file, writable, append):
        self.owner, self.fd, self.file = owner, fd, file
        self.writable, self.append, self.lock = writable, append, UNLOCKED


class Handles:
    def __init__(self, paths, budget):
        self.paths, self.budget, self.open_, self.next = paths, budget, {}, 3

    def get(self, owner, rest):
        """(handle, what follows its number); None when owner does not hold it."""
        if len(rest) < 4:
            return None
        h = self.open_.get(struct.unpack_from("<I", rest)[0])
        return (h, rest[4:]) if h and h.owner == owner else None

    def open(self, owner, path, flags):
        """The reply body of an open, or its status."""
        host, held = self.paths.host(path), [h.owner for h in self.open_.values()]
        if not self.budget.may_open(owner, held):
            return wire.ENOSPC
        changing = flags & (CREATE | TRUNC | APPEND | WANT_WRITE)
        if flags & EXCL and not flags & CREATE:
            return wire.EINVAL
        if read_only(path) and changing:
            return wire.EACCES
        if os.path.isdir(host):
            return wire.EISDIR
        exists = os.path.exists(host)
        writable = not read_only(path) and (not exists or os.access(host, os.W_OK))
        if exists and flags & (WANT_WRITE | TRUNC) and not writable:
            return wire.EACCES
        if not exists and flags & CREATE and os.path.isdir(os.path.dirname(host)) \
                and not self.budget.may_name(owner):
            return wire.ENOSPC
        mode = sum(host for bit, host in ((CREATE, os.O_CREAT), (EXCL, os.O_EXCL), (TRUNC, os.O_TRUNC))
                   if flags & bit)
        try:
            fd = os.open(host, mode | (os.O_RDWR if writable else os.O_RDONLY), 0o644)
        except OSError:
            # A file this host will not open for writing (an image it runs)
            # is read as the service reads a file with no write bit.
            if changing:
                raise
            fd, writable = os.open(host, os.O_RDONLY), False
        self.next += 1
        self.open_[self.next] = Handle(owner, fd, os.fstat(fd).st_ino, writable, bool(flags & APPEND))
        self.budget.opened(owner, held + [owner])
        if not exists:
            self.budget.named(self.open_[self.next].file, owner)
        elif flags & TRUNC:
            self.budget.resize(self.open_[self.next].file, 0)
        return struct.pack("<I", self.next)

    def close(self, h):
        os.close(h.fd)
        del self.open_[next(n for n, x in self.open_.items() if x is h)]

    def end(self, owner):
        """The handles of a process that ended are closed, locks and all."""
        for h in [h for h in self.open_.values() if h.owner == owner]:
            self.close(h)

    def lock(self, h, want):
        others = [x.lock for x in self.open_.values() if x is not h and x.file == h.file]
        if want == EXCLUSIVE and any(others) or want == SHARED and EXCLUSIVE in others:
            return wire.EAGAIN
        h.lock = want
        return 0
