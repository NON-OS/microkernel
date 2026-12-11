# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A Python mirror of nox_verify v4 format-7 reader
(NON-OS/STARKs at a41bb8bb0dac, stark_proofs/src/proof_wire/shared.rs,
deserialize_rounds_shared), the oracle the Vyper decoder is tested against.
It returns each section byte offset and count, or None where the Rust
reader refuses."""

P = 2**64 - 2**32 + 1
HEADER = 40
DIGEST = 32
FOLD = 8


class Refused(Exception):
    pass


class Reader:
    def __init__(self, b, i=HEADER):
        self.b, self.i = b, i

    def take(self, n):
        if self.i + n > len(self.b):
            raise Refused("short")
        s, self.i = self.b[self.i:self.i + n], self.i + n
        return s

    def remaining(self):
        return max(0, len(self.b) - self.i)

    def u32(self):
        return int.from_bytes(self.take(4), "little")

    def u64(self):
        return int.from_bytes(self.take(8), "little")

    def count(self, each):
        n = self.u32()
        if n > self.remaining() // max(each, 1):
            raise Refused("count")
        return n

    def fp(self):
        v = self.u64()
        if v >= P:
            raise Refused("fp")
        return v

    def fp2s(self):
        at, n = self.i, self.count(16)
        for _ in range(2 * n):
            self.fp()
        return at, n

    def stream(self):
        at, n = self.i, self.count(DIGEST)
        self.take(DIGEST * n)
        return at, n


def decode(b, trace_width, grind_chunks, commit_grind):
    """The offsets of format 7 sections, or None where Rust refuses."""
    try:
        r = Reader(b)
        out = {"perm_root": r.i}
        r.take(DIGEST)
        region_width = r.u32()
        out["trace_root"] = r.i
        r.take(DIGEST)
        out["comp_root"] = r.i
        r.take(DIGEST)
        out["ood"] = r.fp2s()
        n_layers = r.count(DIGEST)
        out["roots"] = (r.i, n_layers)
        r.take(DIGEST * n_layers)
        out["final"] = r.fp2s()
        n_q = r.count(16 * FOLD * max(n_layers, 1))
        out["fri_queries"] = (r.i, n_q)
        for _ in range(n_q * n_layers * FOLD * 2):
            r.fp()
        out["pow"] = r.i
        r.u64()
        for _ in range(max(grind_chunks, 1) - 1):
            r.u64()
        for _ in range(n_layers if commit_grind else 0):
            r.u64()
        row_width = r.u32()
        if row_width != trace_width or row_width <= region_width:
            raise Refused("row width")
        if n_q * (8 * row_width + 16) > r.remaining():
            raise Refused("queries")
        out["queries"] = (r.i, row_width)
        for _ in range(n_q * (row_width + 2)):
            r.fp()
        out["periodic_z"] = r.fp2s()
        out["deep_nonce"] = r.i
        r.u64()
        n_periodic = out["periodic_z"][1]
        if n_q * 8 * n_periodic > r.remaining():
            raise Refused("periodic")
        out["openings"] = r.i
        for _ in range(n_q * n_periodic):
            r.fp()
        out["streams"] = [r.stream() for _ in range(n_layers + 4)]
        if r.remaining() != 0:
            raise Refused("trailing")
        out["region_width"], out["n_layers"], out["n_q"] = region_width, n_layers, n_q
        return out
    except Refused:
        return None
