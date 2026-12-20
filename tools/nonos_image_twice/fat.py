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
"""The files of a FAT12, FAT16 or FAT32 volume read from its bytes, each with
the fields two builds could disagree on: its contents, its size, its
attributes and its three timestamps.

It reads, never writes, and needs no mtools, so image-twice can name the file
behind a differing block of an ESP on any machine. Corrupt input ends in
FatError, never in a loop: a cluster chain longer than the volume is refused.
"""

import hashlib
import struct


class FatError(ValueError):
    pass


class Volume:
    def __init__(self, data):
        if len(data) < 512 or data[510:512] != b"\x55\xaa":
            raise FatError("no boot sector signature")
        bps, spc, reserved, nfats, root_entries, total16 = struct.unpack_from("<HBHBHH", data, 11)
        fat16, = struct.unpack_from("<H", data, 22)
        total32, fat32 = struct.unpack_from("<II", data, 32)
        if bps not in (512, 1024, 2048, 4096) or spc == 0 or nfats == 0:
            raise FatError("boot sector geometry out of range")
        self.data, self.bps, self.cluster = data, bps, bps * spc
        fat_sectors = fat16 or fat32
        self.fat = reserved * bps
        root_sectors = (root_entries * 32 + bps - 1) // bps
        self.root16 = (reserved + nfats * fat_sectors) * bps
        self.heap = self.root16 + root_sectors * bps
        total = total16 or total32
        self.clusters = (total * bps - self.heap) // self.cluster
        # The type follows from the cluster count alone (Microsoft FAT spec).
        self.bits = 12 if self.clusters < 4085 else 16 if self.clusters < 65525 else 32
        self.root32 = struct.unpack_from("<I", data, 44)[0] if self.bits == 32 else None
        self.root_entries = root_entries

    def next(self, n):
        if self.bits == 32:
            return struct.unpack_from("<I", self.data, self.fat + 4 * n)[0] & 0x0FFFFFFF
        if self.bits == 16:
            return struct.unpack_from("<H", self.data, self.fat + 2 * n)[0]
        v = struct.unpack_from("<H", self.data, self.fat + n * 3 // 2)[0]
        return v >> 4 if n & 1 else v & 0xFFF

    def chain(self, first):
        end = {12: 0xFF8, 16: 0xFFF8, 32: 0x0FFFFFF8}[self.bits]
        n, out = first, []
        while 2 <= n < end:
            if n >= self.clusters + 2 or len(out) > self.clusters:
                raise FatError(f"cluster chain from {first} leaves the volume")
            out.append(n)
            n = self.next(n)
        return out

    def read(self, first, size=None):
        at = [self.heap + (n - 2) * self.cluster for n in self.chain(first)]
        # A bounded slice per cluster: one to the end of the volume copied the
        # rest of it for every cluster, hours on a real ESP.
        parts = [self.data[a:a + self.cluster] for a in at]
        body = b"".join(parts)
        if size is not None and len(body) < size:
            raise FatError(f"file from cluster {first} shorter than its size")
        return body if size is None else body[:size]

    def root(self):
        if self.root32 is not None:
            return self.read(self.root32)
        return self.data[self.root16:self.root16 + self.root_entries * 32]


def entries(raw):
    """(name, record) for each live short entry of a directory, the long
    name joined from the entries before it where one is there."""
    lfn = []
    for at in range(0, len(raw) - 31, 32):
        e = raw[at:at + 32]
        if e[0] == 0:
            return
        if e[0] == 0xE5:
            lfn = []
            continue
        if e[11] == 0x0F:
            lfn.insert(0, e[1:11] + e[14:26] + e[28:32])
            continue
        if e[11] & 0x08:
            lfn = []
            continue
        long = b"".join(lfn).decode("utf-16-le", "replace").split("\0")[0]
        base, ext = e[:8].decode("latin-1").rstrip(), e[8:11].decode("latin-1").rstrip()
        # Windows NT keeps an all-lowercase 8.3 name in these two bits, no long name.
        base, ext = (base.lower() if e[12] & 0x08 else base), (ext.lower() if e[12] & 0x10 else ext)
        lfn = []
        yield long or (f"{base}.{ext}" if ext else base), e


def files(data):
    """{path: (sha256, size, attributes, created, written, accessed)} for every
    file and directory of the volume; a directory hashes to None."""
    v, out, pending = Volume(data), {}, [("", None)]
    while pending:
        prefix, first = pending.pop()
        raw = v.root() if first is None else v.read(first)
        for name, e in entries(raw):
            if name in (".", ".."):
                continue
            attr = e[11]
            ctime, cdate, adate, hi, wtime, wdate, lo, size = struct.unpack_from("<HHHHHHHI", e, 14)
            first_c = (hi << 16 | lo) if v.bits == 32 else lo
            path = f"{prefix}/{name}"
            if attr & 0x10:
                if len(out) > v.clusters * v.cluster // 32:
                    raise FatError("more entries than the volume can hold")
                pending.append((path, first_c))
                digest = None
            else:
                digest = hashlib.sha256(v.read(first_c, size) if size else b"").hexdigest()
            out[path] = (digest, size, attr, (cdate, ctime, e[13]), (wdate, wtime), adate)
    return out
