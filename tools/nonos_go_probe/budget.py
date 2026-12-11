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
"""What the store lets its clients hold
(userland/capsule_vfs/src/store/fdtable/budget.rs and types.rs): 8192
names in all and 2048 made by one process, 1024 open handles and 512 of
one process, and 160 MiB in the files clients made. Past any of them the
service answers ENOSPC. The count here is kinder than the service on two
points, so a run within it can still be refused on NONOS: a file counts by
its length where the service counts what it allocated, and of what was in
the store before the run only the files count as names."""

import os

MAX_FILES, NAMES_PER_OWNER = 8192, 2048
MAX_OPEN, PER_OWNER_OPEN = 1024, 512
DATA_BYTES_MAX = 160 << 20


class Budget:
    def __init__(self, root):
        self.seed = sum(len(files) for _, _, files in os.walk(root))
        # By the inode of the host: the process that made a name, and the
        # bytes a file a client made holds.
        self.owner, self.size, self.bytes = {}, {}, 0
        self.most = {"names": self.seed, "names of one process": 0, "bytes": 0,
                     "handles": 0, "handles of one process": 0}

    def high(self, what, n):
        self.most[what] = max(self.most[what], n)

    def names_of(self, owner):
        return sum(1 for o in self.owner.values() if o == owner)

    def may_name(self, owner, more=1):
        """Whether owner may make more names."""
        return (self.seed + len(self.owner) + more <= MAX_FILES
                and self.names_of(owner) + more <= NAMES_PER_OWNER)

    def named(self, ino, owner):
        self.owner[ino], self.size[ino] = owner, 0
        self.high("names", self.seed + len(self.owner))
        self.high("names of one process", self.names_of(owner))

    def dropped(self, ino):
        if self.owner.pop(ino, None) is not None:
            self.bytes -= self.size.pop(ino)

    def may_open(self, owner, held):
        """Whether owner may open one more handle beside those of the
        owners in held."""
        return len(held) < MAX_OPEN and held.count(owner) < PER_OWNER_OPEN

    def opened(self, owner, held):
        self.high("handles", len(held))
        self.high("handles of one process", held.count(owner))

    def resize(self, ino, size, grow_only=False):
        """Whether the file may hold size bytes; it is counted when it may.
        A file no client made is not counted, as the service leaves the
        files of the seed out."""
        if ino not in self.owner or grow_only and size <= self.size[ino]:
            return True
        if self.bytes - self.size[ino] + size > DATA_BYTES_MAX:
            return False
        self.bytes += size - self.size[ino]
        self.size[ino] = size
        self.high("bytes", self.bytes)
        return True

    def lines(self):
        bounds = (MAX_FILES, NAMES_PER_OWNER, DATA_BYTES_MAX, MAX_OPEN, PER_OWNER_OPEN)
        return [f"{what} {n} of {bound}" for (what, n), bound in zip(self.most.items(), bounds)]
