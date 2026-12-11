# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""No one is needed. The pool has no role, keeper, oracle or upgrade path:
its only state-changing entries are settle and claim, open to any account,
and nothing it holds can be changed after deployment. And one user alone,
with every other user gone, deposits, transfers, withdraws and claims."""

import json
import os
import subprocess

import boa

import shield_kit as K
import shield_record as sr
from conftest import load

U = sr.UNIT


def abi():
    out = subprocess.run(["vyper", "-p", K.SRC, "-f", "abi", os.path.join(K.SRC, "NoxShieldPool.vy")],
                         capture_output=True, text=True, check=True).stdout
    return json.loads(out)


def test_only_settle_and_claim_change_state():
    entries = abi()
    changing = {e["name"] for e in entries if e["type"] == "function" and e["stateMutability"] not in ("view", "pure")}
    assert changing == {"settle", "claim"}
    assert not any(e["type"] in ("fallback", "receive") for e in entries), "nothing receives ETH outside settle"
    ctor = next(e for e in entries if e["type"] == "constructor")
    assert [i["name"] for i in ctor["inputs"]] == ["verifier", "verifier_codehash", "token"]


def test_no_entry_is_restricted_to_a_caller():
    """Every entry works from any account: no msg.sender role exists to check."""
    src = "".join(open(os.path.join(K.SRC, f)).read() for f in os.listdir(K.SRC) if f.startswith(("shield_", "NoxShield")))
    assert "msg.sender ==" not in src.replace("who == msg.sender", "")


def test_one_user_alone():
    nox = load("token.vy", 0)
    pool, _ = K.deploy(nox)
    alone = boa.env.generate_address("alone")
    boa.env.set_balance(alone, 10**24)
    nox.mint(alone, 10**6 * U)
    me = bytes.fromhex(alone[2:])
    with boa.env.prank(alone):
        nox.approve(pool.address, 10**6 * U)
    tok = bytes.fromhex(nox.address[2:])

    def settle(value=0, **kw):
        K.settle(pool, K.record(pool, **kw), payee=alone, value=value, sender=alone)
        K.new_tx()

    settle(value=5 * 10**6 * U, amount_in=5 * 10**6, to=me)
    settle(amount_in=10**6, asset=tok, to=me)
    for _ in range(20):
        settle(fee=1, root_index=max(0, pool.count() - 8191))
    out = os.urandom(20)
    settle(amount_out=4 * 10**6, to=out)
    settle(amount_out=10**6, asset=tok, to=out)
    assert boa.env.get_balance("0x" + out.hex()) == 4 * 10**6 * U
    assert nox.balanceOf("0x" + out.hex()) == 10**6 * U
    assert pool.count() == 24


def test_honest_roots_rebuild_from_the_records_alone():
    """Records whose new roots are the Poseidon2 inserts of their commitments,
    settled one by one; the tree recomputed from the records alone gives every
    root the pool holds, the empty root first."""
    import shield_poseidon as pos
    nox = load("token.vy", 0)
    pool, _ = K.deploy(nox)
    boa.env.set_balance(boa.env.eoa, 10**24)
    honest, sent = pos.Tree(), []
    for _ in range(5):
        cms = [K.word() for _ in range(3)]
        raw = bytearray(K.record(pool))
        for j in range(3):
            raw[sr.span(f"cm{j}")] = cms[j]
        raw[sr.span("new_root")] = honest.insert(*cms)
        K.settle(pool, bytes(raw))
        sent.append(bytes(raw))
    tree = pos.Tree()
    assert pool.root(0) == tree.root()
    for i, raw in enumerate(sent):
        assert pool.root(i + 1) == tree.insert(*(raw[sr.span(f"cm{j}")] for j in range(3)))
