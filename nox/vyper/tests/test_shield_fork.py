# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""End to end on a local anvil node (Prague): a plain ERC-20 with $NOX
supply and decimals (tests/harness/plain_token.vy), the pool, and a user
who deposits ETH and NOX, transfers privately and withdraws both to
addresses that hold nothing. Every step is a real
signed transaction sent over JSON-RPC to the node, and each receipt gas
is recorded. Nothing leaves the machine: the node is spawned here, on
localhost, with the published development accounts of anvil. Skipped unless
anvil is found (NOX_ANVIL, or anvil on PATH; CI installs it).
NOX_SHIELD_NODE names a node already running at http://127.0.0.1:PORT
instead, such as the devnet node after tools/devnet.py, so the kit
deploys there. The verifier is the stand-in that accepts keccak256 of
the 66 public words, until NON-OS/STARKs ships it. Run with -s to print
the gas table.

A behaviour test, not the gas source: the node runs Prague, which prices
MODEXP below Osaka (EIP-7883). The pool calls no MODEXP, so these receipts
match Osaka for this code, but the budget figures come from
tests/test_shield_gas.py."""

import os

import pytest
from eth_abi import decode
from eth_hash.auto import keccak

import shield_change as ch
import shield_kit as K
import shield_poseidon as pos
import shield_record as sr
from conftest import HERE
from shield_node import ANVIL, NODE, attach, spawn

SUPPLY = 795_461_437_198_953_677_663_408_004  # $NOX total supply
U = sr.UNIT

# CI installs anvil from the pinned foundry tarball, so this suite runs
# there; the reason below matches none of the skips CI allows, so a run
# without anvil fails there instead of passing silently.
pytestmark = pytest.mark.skipif(not (ANVIL or NODE),
                                reason="anvil not found (NOX_ANVIL or PATH) and NOX_SHIELD_NODE not set")


@pytest.fixture(scope="module")
def node():
    if NODE:
        yield attach(NODE)
        return
    proc, client = spawn()
    try:
        yield client
    finally:
        proc.terminate()
        proc.wait()


def test_lone_transfer_end_to_end(node):
    me = node.acct.address
    v = node.deploy(os.path.join(HERE, "harness", "shield_verifier_stub.vy"), [], [])
    nox = node.deploy(os.path.join(HERE, "harness", "plain_token.vy"), ["string", "string", "uint8", "uint256", "address"],
                      ["NOX", "NOX", 18, SUPPLY, me])
    codehash = keccak(bytes.fromhex(node.rpc("eth_getCode", v, "latest")[2:]))
    pool = node.deploy(os.path.join(K.SRC, "NoxShieldPool.vy"), ["address", "bytes32", "address"],
                       [v, codehash, nox])
    assert node.call(nox, "totalSupply()", [], [], ["uint256"])[0] == SUPPLY
    roots = [K.EMPTY_ROOT]
    pool_b, me_b, tok = bytes.fromhex(pool[2:]), bytes.fromhex(me[2:]), bytes.fromhex(nox[2:])

    def settle(value=0, root_index=None, **kw):
        n = len(roots) - 1
        i = n if root_index is None else root_index
        rec = sr.encode({"insert_index": n, "root_index": i, "new_root": K.word(), "nf0": K.word(), "nf1": K.word(),
                         "cm0": K.word(), "cm1": K.word(), "cm2": K.word(), "fee": 0, "tip": 0, "amount_in": 0,
                         "amount_out": 0, "asset": bytes(20), "counterparty": bytes(20),
                         "notes": os.urandom(sr.NOTES), **kw})
        words = sr.public_words(rec, node.chain_id, pool_b, me_b, roots[n], roots[i])
        receipt = node.tx(pool, "settle(bytes,bytes,address)", ["bytes", "bytes", "address"],
                          [rec, sr.stand_in_proof(words), me], value)
        roots.append(rec[sr.span("new_root")])
        return int(receipt["gasUsed"], 16)

    table = {}
    table["deposit ETH"] = settle(value=2 * 10**9 * U, amount_in=2 * 10**9, counterparty=me_b)
    node.tx(nox, "approve(address,uint256)", ["address", "uint256"], [pool, 10**9 * U])
    table["deposit NOX"] = settle(amount_in=10**9, asset=tok, counterparty=me_b)
    table["private transfer"] = settle(root_index=1)
    empty_eth, empty_nox = os.urandom(20), os.urandom(20)
    table["withdraw ETH to an empty address"] = settle(amount_out=10**9, counterparty=empty_eth)
    table["withdraw NOX to an empty address"] = settle(amount_out=4 * 10**8, asset=tok, counterparty=empty_nox)
    assert node.call(pool, "count()", [], [], ["uint256"])[0] == 5
    assert int(node.rpc("eth_getBalance", "0x" + empty_eth.hex(), "latest"), 16) == 10**9 * U
    assert node.call(nox, "balanceOf(address)", ["address"], ["0x" + empty_nox.hex()], ["uint256"])[0] == 4 * 10**8 * U
    print("\nlocal anvil, whole transactions (stand-in verifier, 32-byte proof):")
    for k, g in table.items():
        print(f"  {k:36s} {g:>9,}")


def test_fresh_sync_from_chain_data_alone(node):
    """A wallet with nothing but the node rebuilds every record, the spent set
    and the Poseidon2 note tree itself from the pool logs and the
    transactions' calldata, each record checked against the hash its event
    carries, and every root it computes equal to those of the pool; and the sender,
    holding only its spending secret, finds every change note it made."""
    me = node.acct.address
    # Logs are read from here: on a fork, the blocks before belong to the
    # forked chain, which the node would fetch for nothing.
    start = node.rpc("eth_blockNumber")
    v = node.deploy(os.path.join(HERE, "harness", "shield_verifier_stub.vy"), [], [])
    codehash = keccak(bytes.fromhex(node.rpc("eth_getCode", v, "latest")[2:]))
    nox = node.deploy(os.path.join(HERE, "harness", "plain_token.vy"), ["string", "string", "uint8", "uint256", "address"],
                      ["NOX", "NOX", 18, SUPPLY, me])
    pool = node.deploy(os.path.join(K.SRC, "NoxShieldPool.vy"), ["address", "bytes32", "address"],
                       [v, codehash, nox])
    pool_b, me_b, roots, sent = bytes.fromhex(pool[2:]), bytes.fromhex(me[2:]), [K.EMPTY_ROOT], []
    honest, sk = pos.Tree(), [int.from_bytes(os.urandom(8), "big") % sr.P for _ in range(4)]
    nk, pk = ch.keys(sk)
    for k in range(6):
        n = len(roots) - 1
        kw = {"amount_in": 10**9, "counterparty": me_b} if k == 0 else {}
        nf0, nf1, rho0 = K.word(), K.word(), [k + 1] * 4
        cms = ch.outputs(nk, pk, [9] * 4, nf0, nf1, [k, 100 + k, 200 + k], bytes(20), rho0)
        rec = sr.encode({"insert_index": n, "root_index": max(0, n - 2), "new_root": honest.insert(*cms),
                         "nf0": nf0, "nf1": nf1, "cm0": cms[0], "cm1": cms[1], "cm2": cms[2],
                         "fee": 0, "tip": 0,
                         "amount_in": 0, "amount_out": 0, "asset": bytes(20), "counterparty": bytes(20),
                         "notes": bytes(sr.NOTES), **kw})
        rec = rec[: sr.HEADER] + os.urandom(sr.PAYMENT) + ch.sealed(nk, rec[: sr.HEADER], [k, 100 + k, 200 + k])
        words = sr.public_words(rec, node.chain_id, pool_b, me_b, roots[n], roots[max(0, n - 2)])
        node.tx(pool, "settle(bytes,bytes,address)", ["bytes", "bytes", "address"],
                [rec, sr.stand_in_proof(words), me], 10**9 * U if k == 0 else 0)
        roots.append(rec[sr.span("new_root")])
        sent.append(rec)

    # A fresh wallet: only the node logs and transactions from here on.
    topic = "0x" + keccak(b"Transfer(uint256,bytes32)").hex()
    logs = node.rpc("eth_getLogs", {"address": pool, "fromBlock": start, "toBlock": "latest", "topics": [topic]})
    rebuilt, rebuilt_roots = [], [node.call(pool, "root(uint256)", ["uint256"], [0], ["bytes32"])[0]]
    for log in logs:
        tx = node.rpc("eth_getTransactionByHash", log["transactionHash"])
        record, _, _ = decode(["bytes", "bytes", "address"], bytes.fromhex(tx["input"][10:]))
        assert int(log["topics"][1], 16) == len(rebuilt), "events arrive in index order"
        assert keccak(record) == bytes.fromhex(log["data"][2:]), "calldata is the record the pool accepted"
        rebuilt.append(record)
        rebuilt_roots.append(record[sr.span("new_root")])
    assert rebuilt == sent
    tree = pos.Tree()
    assert tree.root() == rebuilt_roots[0]
    for i, record in enumerate(rebuilt):
        assert tree.insert(*(record[sr.span(f"cm{j}")] for j in range(3))) == rebuilt_roots[i + 1]
    count = node.call(pool, "count()", [], [], ["uint256"])[0]
    assert count == len(rebuilt)
    for i in range(count + 1):
        assert node.call(pool, "root(uint256)", ["uint256"], [i], ["bytes32"])[0] == rebuilt_roots[i]
    for record in rebuilt:
        for nf in (record[sr.span("nf0")], record[sr.span("nf1")]):
            assert node.call(pool, "spent(bytes32)", ["bytes32"], [nf], ["bool"])[0]
    found = ch.scan(sk, rebuilt)
    assert [f["value"] for f in found] == [v for k in range(6) for v in (100 + k, 200 + k)]
    assert [f["position"] for f in found] == [4 * k + j for k in range(6) for j in (1, 2)]
