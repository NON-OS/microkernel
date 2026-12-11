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
"""the one streaming pass of PV4 over an image: canary search over every byte and
per-block entropy over the measured LBAs. Memory stays at one chunk.

A block that is partly a plain range is measured on its other sectors. Shannon
entropy measured on n bytes of uniform noise falls short of 8 by about
255 / (2 n ln 2) bits, so a block shorter than 4096 bytes has its threshold
lowered by the extra shortfall: the same noise passes at any length."""

import heapq
import math
from collections import Counter, namedtuple

SECTOR = 512
BLOCK = 4096
CHUNK = 1 << 20
XLOGX = [0.0] + [c * math.log2(c) for c in range(1, BLOCK + 1)]

Result = namedtuple("Result", "blocks zero plain measured low lowest canaries")


class Unreadable(Exception):
    """An input that could not be read, or ranges outside the image; exit 2."""


def entropy(data):
    """Shannon entropy of data in bits per byte."""
    n = len(data)
    return math.log2(n) - sum(XLOGX[c] for c in Counter(data).values()) / n


def shortfall(n):
    return 255 / (2 * n * math.log(2))


def needles(canaries):
    for text in canaries:
        yield text, "utf-8", text.encode("utf-8")
        yield text, "utf-16le", text.encode("utf-16-le")


class Scan:
    def __init__(self, from_lba, to_lba, plain, min_bits):
        self.start, self.end = from_lba * SECTOR, (to_lba + 1) * SECTOR
        self.plain, self.min_bits = plain, min_bits
        self.counts = Counter()
        self.lowest = []  # a max-heap of the 10 lowest, as (-entropy, offset, low)

    def block(self, offset, data):
        first, last = offset // SECTOR, (offset + len(data)) // SECTOR - 1
        if any(a <= last and first <= b for a, b in self.plain):
            data = b"".join(data[i:i + SECTOR] for i in range(0, len(data), SECTOR)
                            if not any(a <= first + i // SECTOR <= b for a, b in self.plain))
        self.counts["blocks"] += 1
        if not data:
            self.counts["plain"] += 1
            return
        if data.count(0) == len(data):
            self.counts["zero"] += 1
            return
        bits = entropy(data)
        low = bits < self.min_bits - shortfall(len(data)) + shortfall(BLOCK)
        self.counts["measured"] += 1
        self.counts["low"] += low
        item = (-bits, -offset, low)
        if len(self.lowest) < 10:
            heapq.heappush(self.lowest, item)
        elif item > self.lowest[0]:
            heapq.heapreplace(self.lowest, item)


def scan(path, from_lba, to_lba, plain, canaries, min_bits):
    s = Scan(from_lba, to_lba, plain, min_bits)
    wanted = list(needles(canaries))
    keep = max((len(n) for _, _, n in wanted), default=1) - 1
    found, tail, pending, pending_at, pos = [], b"", b"", s.start, 0
    with open(path, "rb") as f:
        while True:
            chunk = f.read(CHUNK)
            if not chunk:
                break
            window = tail + chunk
            for text, encoding, needle in wanted:
                i = window.find(needle)
                while i != -1:
                    if i + len(needle) > len(tail):
                        found.append((text, encoding, pos - len(tail) + i))
                    i = window.find(needle, i + 1)
            tail = window[len(window) - keep:] if keep else b""
            lo, hi = max(pos, s.start), min(pos + len(chunk), s.end)
            if lo < hi:
                pending += chunk[lo - pos:hi - pos]
                whole = len(pending) - len(pending) % BLOCK
                for i in range(0, whole, BLOCK):
                    s.block(pending_at + i, pending[i:i + BLOCK])
                pending, pending_at = pending[whole:], pending_at + whole
            pos += len(chunk)
    if pos < s.end:
        raise Unreadable(f"{path}: ended at byte {pos}, before the measured region's end {s.end}")
    if pending:
        s.block(pending_at, pending)
    lowest = sorted((-b, -o, low) for b, o, low in s.lowest)
    c = s.counts
    return Result(c["blocks"], c["zero"], c["plain"], c["measured"], c["low"], lowest,
                  sorted(found, key=lambda x: x[2]))
