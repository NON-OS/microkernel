# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A Python mirror of the format-7 transcript of nox_verify v4 (NON-OS/STARKs at
a41bb8bb0dac, docs/17-transcript.md, nonos-stark/src/transcript.rs and the
replay in air/verify_ext_rounds.rs and fri_ext/verify.rs) at the attestation
point, the oracle the Vyper transcript is tested against. `replay` returns
every state in order and the challenges, or None where a grind fails."""

from eth_hash.auto import keccak

from v4_wire import P, decode

LOG_N = 23
DEEP_BITS, COMMIT_BITS, CHUNK_BITS, CHUNKS = 19, 21, 25, 8
SHAPE = 4  # the shape of the attestation point id


class T:
    def __init__(self, label):
        self.s = keccak(label)
        self.log = []

    def mix(self, tag, data=b""):
        self.s = keccak(bytes([tag]) + self.s + data)
        self.log.append((tag, self.s))

    def stream(self, tag, n):
        out = []
        while len(out) < n:
            self.mix(tag)
            for j in range(4):
                w = int.from_bytes(self.s[8 * j:8 * j + 8], "little")
                if w < P and len(out) < n:
                    out.append(w)
        return out

    def pow(self, nonce, bits):
        h = keccak(bytes([5]) + self.s + nonce)
        if bits and int.from_bytes(h[:8], "little") >> (64 - bits):
            return False
        self.mix(5, nonce)
        return True

    def index(self):
        self.mix(4)
        return int.from_bytes(self.s[:8], "little") & ((1 << LOG_N) - 1)


def replay(b, words):
    L = decode(b, 33, 8, True)
    if L is None:
        return None
    at = lambda o, n: b[o:o + n]
    t = T(b"NONOS-STARK-EXT")
    t.mix(2, b"".join(w.to_bytes(8, "little") for w in words))
    t.mix(1, at(L["trace_root"], 32))
    beta, gamma = t.stream(6, 2), t.stream(6, 2)
    t.mix(1, at(L["perm_root"], 32))
    alpha = t.stream(6, 2)
    t.mix(1, at(L["comp_root"], 32))
    z = t.stream(6, 2)
    o, n = L["ood"]
    t.mix(2, at(o + 4, 16 * n))
    po, pn = L["periodic_z"]
    t.mix(2, at(po + 4, 16 * pn))
    if not t.pow(at(L["deep_nonce"], 8), DEEP_BITS):
        return None
    deep = t.stream(9, 2 * (n + 1 + pn))
    t.mix(8)
    seed = t.s
    f = T(b"NONOS-STARK-FRI-EXT")
    f.mix(1, seed)
    folds = []
    nl = L["n_layers"]
    for m in range(nl):
        f.mix(1, at(L["roots"][0] + 32 * m, 32))
        if not f.pow(at(L["pow"] + 8 * (CHUNKS + m), 8), COMMIT_BITS):
            return None
        folds.append(f.stream(6, 2))
    fo, fn = L["final"]
    f.mix(2, at(fo + 4, 16 * fn))
    f.mix(10, bytes([SHAPE]))
    for c in range(CHUNKS):
        if not f.pow(at(L["pow"] + 8 * c, 8), CHUNK_BITS):
            return None
    pos = [f.index() for _ in range(L["n_q"])]
    return {"log": t.log + f.log, "beta": beta, "gamma": gamma, "alpha": alpha, "z": z,
            "deep": deep, "folds": folds, "positions": pos}
