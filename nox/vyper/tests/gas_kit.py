# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The gas recorder for test_gas_table.py, and two of its scenes: the
machines' registration with the release registry, and the claim of NOX v2 and
transfers. Each call is measured as its own transaction (Gas.fresh)."""

import boa

from bond_kit import MIN_BOND, POSTURE, proof
from test_nox_deploy import N, op
from test_token import BALANCES, HOLDERS, pair
from test_token import proof as claim_proof

DAY = 86400


class Gas:
    def __init__(self):
        self.rows = []

    @staticmethod
    def fresh():
        """Starts a transaction: earlier writes committed, warm sets empty."""
        boa.env.evm.vm.state.lock_changes()
        boa.env._reset_access_counters()

    def last(self, contract, fn):
        """Records the call just made on `contract`."""
        c = contract._computation
        used, refund = c.get_gas_used(), c.get_gas_refund()
        gross = 21000 + sum(16 if b else 4 for b in bytes(c.msg.data)) + used
        self.rows.append((contract.contract_name, fn, used, refund,
                          gross - min(refund, gross // 5)))

    def __call__(self, who, contract, fn, *args):
        self.fresh()
        with boa.env.prank(who):
            out = getattr(contract, fn)(*args)
        self.last(contract, fn)
        return out


def bond_and_registry(g, k):
    mids = [k.register(i, 10 * MIN_BOND, anchor=b"\x00" * 32) for i in range(N - 1)]
    o9 = op(k, N - 1)
    k.token.mint(o9, 11 * MIN_BOND)
    with boa.env.prank(o9):
        k.token.approve(k.b.address, 11 * MIN_BOND)
    ref = boa.env.evm.patch.block_number - 1
    q, r, s = k.signed_quote(N - 1, o9, ref)
    mids.append(g(o9, k.b, "register", k.registration(N - 1, o9, o9, ref, b"\x00" * 32),
                  POSTURE, q, r, s, proof(k.levels, N - 1), 10 * MIN_BOND))
    g(o9, k.b, "topUpBond", mids[-1], MIN_BOND)
    boa.env.time_travel(seconds=7 * DAY)
    for m in mids[:-1]:
        k.b.warm(m)
    g(o9, k.b, "warm", mids[-1])
    r2 = k.release_of(b"\x22" * 32)
    a2 = g(o9, k.reg, "publish", b"\x51" * 32, b"\x52" * 32, r2)
    for i in range(3):
        g(op(k, i), k.reg, "attest", a2, mids[i], r2)
    boa.env.time_travel(seconds=7 * DAY)
    g(o9, k.reg, "releaseLock", a2, mids[0])
    ref = boa.env.evm.patch.block_number - 1
    q, r, s = k.signed_quote(3, op(k, 3), ref, digest=b"\x22" * 32)
    g(op(k, 3), k.b, "reattest", mids[3], k.image_of(b"\x22" * 32), a2, ref, POSTURE, q, r, s)
    return mids


def token_and_claim(g):
    v2, c, snap = pair()
    h, other = HOLDERS[0], HOLDERS[1]
    g(h, c, "claim", h, BALANCES[h], claim_proof(snap, h))
    g(h, v2, "transfer", other, 10**18)
    g(h, v2, "approve", other, 10**18)
    g(other, v2, "transferFrom", h, other, 10**18)
