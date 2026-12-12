# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The gas of every call a holder, buyer, creator, machine operator, juror
or challenger sends, measured on the contracts deployed together, and held
to the table in docs/gas.md. Each call is measured as its own transaction:
before it, the pending changes of the EVM are committed (so the first write of a slot
costs what it costs, EIP-2200) and the warm sets emptied (EIP-2929). A row
gives the execution gas, the refund, and what the transaction is charged:
21,000, 16 gas per non-zero and 4 per zero calldata byte (EIP-2028), plus
execution, less the refund capped at a fifth of that (EIP-3529).
EIP-7623 floor and access lists are not applied. The test EVM is
deterministic, so a change that moves any figure fails here until the
table is regenerated with NOX_WRITE_GAS=1."""

import os

import boa
import pytest
from eth_abi import encode
from eth_hash.auto import keccak

from gas_kit import N, Gas, bond_and_registry
from jury_kit import mine_with_hashes
from mix_kit import proved
from test_channels import NONE, PAYER, RECLAIM
from test_nox_access import ESCROWED, PAID, TAG_BOUNTY, TAG_VAULT, listed, pay
from test_nox_deploy import FEE, STAKE, deploy, op
from vouchers import sign, voucher

TABLE = os.path.join(os.path.dirname(__file__), "..", "docs", "gas.md")
DAY = 86400
HEAD = ("| Contract | Call | Execution | Refund | Transaction |\n"
        "|---|---|---:|---:|---:|\n")


def market(g, k):
    seller, buyer = boa.env.generate_address("seller"), boa.env.generate_address("buyer")
    price = 7 * 10**18 + 3
    g.fresh()
    lid = listed(k, 2, PAID, price, seller)
    g.last(k.s, "list")
    pay(k, buyer, k.s.address, 4 * price)
    g(buyer, k.s, "buy", lid, price)
    g(seller, k.s, "withdraw_credit", seller)
    eid = listed(k, 5, ESCROWED, price, seller, salt=b"\x02" * 32)
    g(buyer, k.s, "confirm", g(buyer, k.s, "buyEscrowed", eid, price))
    oid = k.s.buyEscrowed(eid, price, sender=buyer)
    boa.env.time_travel(seconds=31 * DAY)
    g(seller, k.s, "collect", oid)
    pay(k, PAYER.address, k.s.address, 2 * 10**21)
    expiry = boa.env.evm.patch.timestamp + 10 * DAY
    cid = g(PAYER.address, k.s, "open", seller, NONE, 10**21, expiry, RECLAIM)
    g(PAYER.address, k.s, "topUp", cid, 10**20)
    v = voucher(cid, PAYER.address, seller, NONE, 3 * 10**20, expiry)
    g(seller, k.s, "settle", [v], [sign(PAYER.key, k.s.address, v)])
    boa.env.time_travel(seconds=11 * DAY)
    g(PAYER.address, k.s, "close", cid)


def bounty_and_jury(g, k, mids, poster=None):
    poster = poster or boa.env.generate_address("poster")
    reward = 10**20
    vh, vk = keccak(b"hidden tests"), keccak(b"vault key")
    bid = keccak(encode(["bytes32", "uint256", "address", "address", "uint256"],
                        [TAG_BOUNTY, boa.env.evm.patch.chain_id, k.s.address, poster, 0]))
    pay(k, poster, k.s.address, reward + k.s.juryFee())
    now = boa.env.evm.patch.timestamp
    g(poster, k.s, "post", keccak(encode(["bytes32"] * 4, [TAG_VAULT, bid, vh, vk])), reward,
      now + DAY, now + 3 * DAY)
    for i in (0, 1):
        st, sig = k.statement(i, kind=4, subject=bid, body=keccak(op(k, i).encode()))
        g(op(k, i), k.s, "claimBounty", bid, st, sig)
    boa.env.time_travel(seconds=DAY)
    g(poster, k.s, "openVault", bid, vh, vk)
    jid = keccak(encode(["bytes32", "uint256", "address", "uint8", "bytes32", "uint8"],
                        [keccak(b"NONOS.nox.jury.v1"), boa.env.evm.patch.chain_id,
                         k.jury.address, 1, bid, 0]))
    mine_with_hashes(6)
    proved(k.jury.panelOf(jid)[5], lambda hd: g(poster, k.jury, "draw", jid, hd))
    jurors = list(k.jury.panelOf(jid)[10])
    who = {m: op(k, mids.index(m)) for m in jurors}
    salt = b"\x07" * 32
    for m in jurors:
        g(who[m], k.jury, "commitVote", jid, m,
          keccak(encode(["bytes32", "bytes32", "uint256", "bytes32"], [jid, m, 1, salt])))
    boa.env.time_travel(seconds=2 * DAY)
    for m in jurors:
        g(who[m], k.jury, "revealVote", jid, m, 1, salt)
    g(poster, k.jury, "resolve", jid)
    boa.env.time_travel(seconds=2 * DAY)
    g(poster, k.jury, "finalize", jid)


def leaving(g, k, mids):
    challenger = boa.env.generate_address("challenger")
    r3 = k.release_of(b"\x33" * 32)
    a3 = k.reg.publish(b"\x61" * 32, b"\x62" * 32, r3, sender=op(k, 9))
    for i in (4, 5, 6):
        k.reg.attest(a3, mids[i], r3, sender=op(k, i))
    k.token.mint(challenger, FEE + STAKE)
    k.token.approve(k.reg.address, FEE + STAKE, sender=challenger)
    g(challenger, k.reg, "challenge", a3, r3)
    a, sa = k.statement(7, body=b"\x01" * 32)
    b, sb = k.statement(7, body=b"\x02" * 32)
    g(challenger, k.b, "proveEquivocation", a, sa, b, sb)
    g(challenger, k.b, "withdrawCredit", challenger)
    g(op(k, 8), k.b, "claimRewards", mids[8])
    g(op(k, 8), k.b, "requestExit", mids[8])
    boa.env.time_travel(seconds=21 * DAY)
    g(op(k, 8), k.b, "withdrawBond", mids[8])


def table():
    # The scenario addresses, its deployer, its block and its clock, the same
    # run after run whatever ran before it in the process. The deployer of
    # the process is put back at the end.
    eoa = boa.env.eoa
    boa.env.set_random_seed(7)
    boa.env.eoa = boa.env.generate_address("gas table deployer")
    boa.env.evm.patch.timestamp = 1_800_000_000
    boa.env.evm.patch.block_number = 25_000_000
    try:
        return scenario()
    finally:
        boa.env.eoa = eoa


def scenario():
    g = Gas()
    k = deploy(N)
    mids = bond_and_registry(g, k)
    market(g, k)
    bounty_and_jury(g, k, mids)
    leaving(g, k, mids)
    seen, rows = set(), []
    for name, fn, run, refund, tx in g.rows:  # the first of each call
        if (name, fn) not in seen:
            seen.add((name, fn))
            rows.append(f"| {name} | `{fn}` | {run:,} | {refund:,} | {tx:,} |\n")
    return HEAD + "".join(rows)


# Committing changes per transaction consumes the checkpoints of boa, so this test
# runs without its isolation; tools/run_tests.sh gives it a process of its own.
@pytest.mark.ignore_isolation
def test_every_user_call_costs_what_the_table_says():
    got = table()
    with open(TABLE) as f:
        doc = f.read()
    if os.environ.get("NOX_WRITE_GAS") == "1":
        start, end = doc.index(HEAD), doc.index("\n\n", doc.index(HEAD))
        with open(TABLE, "w") as f:
            f.write(doc[:start] + got.rstrip("\n") + doc[end:])
        return
    assert got in doc, "regenerate docs/gas.md with NOX_WRITE_GAS=1:\n" + got
