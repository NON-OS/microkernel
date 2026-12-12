# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Block headers for the seeds of block_mix.vy: a header in the layout a
Prague block has, with a chosen mix, made the header of block n by giving
block n its keccak as hash; and drawing a panel or opening an audit with
that proof, as anyone may."""

import os
import sys

import boa
from eth_utils import keccak

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
from block_header import rlp  # noqa: E402

PROOF_BLOCKS = 128
EPOCH = 7200


def header(n, mix, difficulty=0, mix_len=32, extra=b"", fields=21):
    """A header of block n with the first `fields` of the 21 fields a Prague
    header has (16 London, 20 Cancun); the mix is field 13."""
    h = lambda t: keccak(t + str(n).encode())
    f = [h(b"parent"), h(b"ommers"), h(b"coinbase")[:20], h(b"state"), h(b"txs"),
         h(b"receipts"), b"\x00" * 256, difficulty, n, 36_000_000, 21_000,
         1_800_000_000 + 12 * n, extra, mix[:mix_len], b"\x00" * 8, 7, h(b"withdrawals"),
         0, 0, h(b"beacon"), h(b"requests")]
    return rlp(f[:fields] + [h(b"later%d" % i) for i in range(fields - 21)])


def _hashes():
    """The last 256 block hashes, zero where the chain has none, as the EVM
    reads a block it has no hash for."""
    hs = list(boa.env.evm.patch.prev_hashes)[:256]
    return hs + [b"\x00" * 32] * (256 - len(hs))


def chain_hash(n):
    """The hash the EVM gives for block n, one of the last 256."""
    return _hashes()[boa.env.evm.patch.block_number - n - 1]


def set_hash(n, value):
    hs = _hashes()
    hs[boa.env.evm.patch.block_number - n - 1] = value
    boa.env.evm.patch.prev_hashes = hs


def prove(n, mix=None):
    """Makes block n carry a header whose mix is `mix` (by default the hash
    block n had, so a seed reads as before) and returns that header."""
    hd = header(n, chain_hash(n) if mix is None else mix)
    set_hash(n, keccak(hd))
    return hd


def in_window(n):
    """A proof is due: n has passed, by at most PROOF_BLOCKS."""
    b = boa.env.evm.patch.block_number
    return n < b <= n + PROOF_BLOCKS


def proved(n, call):
    """Runs call(header) with block n carrying a header whose mix is the hash
    the test gave block n, then gives block n that hash back: a seed reads as
    the hash did, for every contract and test reading it after."""
    old = chain_hash(n)
    hd = prove(n, old)
    try:
        return call(hd)
    finally:
        set_hash(n, old)


def draw(jury, jid, **kw):
    """Draws a panel as anyone may: with the header of its draw block while a
    proof is due and the draw would seed (same epoch, within 256 blocks), and
    with no header otherwise."""
    if not hasattr(jury, "compiler_data"):
        # The Solidity reference (an ABI contract) seeds from the hash and
        # has draw(bytes32) only; the proof gives the same seed (proved).
        return jury.draw(jid, **kw)
    n = jury.panelOf(jid)[5]
    b = boa.env.evm.patch.block_number
    if in_window(n) and b // EPOCH == n // EPOCH:
        return proved(n, lambda hd: jury.draw(jid, hd, **kw))
    return jury.draw(jid, **kw)


def audit(tc, **kw):
    """Opens the audit of this epoch with the header of its first block while
    a proof is due, and with no header otherwise."""
    n = boa.env.evm.patch.block_number // EPOCH * EPOCH
    if in_window(n):
        return proved(n, lambda hd: tc.audit(hd, **kw))
    return tc.audit(**kw)
