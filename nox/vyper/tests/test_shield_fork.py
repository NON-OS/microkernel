# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""End to end on a local anvil node (Prague): NOX v2 at its real snapshot
supply, the pool, and a user who deposits ETH and NOX, transfers privately
and withdraws both to addresses that hold nothing. Every step is a real
signed transaction to the local node, and the gas of each receipt is
recorded. Nothing leaves the machine: the node is spawned here, on
localhost, with the published development accounts of anvil. Skipped unless
anvil is found (NOX_ANVIL, or anvil on PATH). The final-layer verifier is
the stand-in that accepts the batch digest itself, until NON-OS/STARKs
ships it. Run with -s to print the gas table."""

import os
import shutil
import socket
import subprocess
import time

import boa
import pytest
from boa.network import NetworkEnv
from eth_account import Account

import shield_kit as K
import shield_record as sr

ANVIL = os.environ.get("NOX_ANVIL") or shutil.which("anvil")
# the published development keys of anvil (its default mnemonic), never funded anywhere real.
DEV_KEYS = ["0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80",
            "0x59c6995e998f97a5a0044966f0945389dc9e86dae88c7a8412f4603b6b78690d"]
SUPPLY = 795_461_437_198_953_677_663_408_004  # the supply of the old token at the snapshot block
U = sr.UNIT

pytestmark = pytest.mark.skipif(not ANVIL, reason="anvil not installed")


@pytest.fixture(scope="module")
def chain():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    node = subprocess.Popen([ANVIL, "--port", str(port), "--hardfork", "prague", "--silent"])
    url = f"http://127.0.0.1:{port}"
    for _ in range(100):
        try:
            socket.create_connection(("127.0.0.1", port), timeout=0.1).close()
            break
        except OSError:
            time.sleep(0.1)
    env = NetworkEnv.from_url(url)
    receipts = []
    send = env._send_txn

    def recording(*a, **kw):
        tx, receipt, trace = send(*a, **kw)
        receipts.append(receipt)
        return tx, receipt, trace

    env._send_txn = recording
    try:
        with boa.swap_env(env):
            deployer, user = (Account.from_key(k) for k in DEV_KEYS)
            boa.env.add_account(deployer)
            boa.env.add_account(user)
            yield env, deployer, user, receipts
    finally:
        node.terminate()
        node.wait()


def gas_of(receipts):
    return int(receipts[-1]["gasUsed"], 16)


def test_lone_transfer_end_to_end(chain):
    env, deployer, user, receipts = chain
    boa.env.eoa = deployer.address
    from conftest import load
    v = load("shield_verifier_stub.vy")
    nox = load(os.path.join(K.SRC, "NoxToken.vy"), "NOX", "NOX", 18, SUPPLY, user.address)
    ep = K.entrypoint()
    from eth_hash.auto import keccak
    pool = boa.load(os.path.join(K.SRC, "NoxShieldPool.vy"), ep.address, v.address,
                    keccak(boa.env.get_code(v.address)), nox.address, K.STAKE, 86400, value=K.STAKE + K.SEED)
    assert nox.totalSupply() == SUPPLY
    chain_id = env.get_chain_id()
    pool_b = bytes.fromhex(pool.address[2:])

    def settle(rec, sender, value=0):
        boa.env.eoa = sender
        proof = sr.batch_digest([rec], chain_id, pool_b, bytes(32), bytes.fromhex(sender[2:]))
        pool.settle(rec, proof, sender, value=value)
        return gas_of(receipts)

    me = bytes.fromhex(user.address[2:])
    table = {}
    table["deposit ETH"] = settle(K.record(amount_in=2 * 10**9, to=me), user.address, value=2 * 10**9 * U)
    boa.env.eoa = user.address
    nox.approve(pool.address, 10**9 * U)
    table["deposit NOX"] = settle(K.record(amount_in=10**9, asset=bytes.fromhex(nox.address[2:]), to=me), user.address)
    table["private transfer"] = settle(K.record(fee=0), user.address)
    empty_eth, empty_nox = os.urandom(20), os.urandom(20)
    table["withdraw ETH to an empty address"] = settle(K.record(amount_out=10**9, to=empty_eth), user.address)
    table["withdraw NOX to an empty address"] = settle(
        K.record(amount_out=4 * 10**8, asset=bytes.fromhex(nox.address[2:]), to=empty_nox), user.address)
    assert env.get_balance("0x" + empty_eth.hex()) == 10**9 * U
    assert nox.balanceOf("0x" + empty_nox.hex()) == 4 * 10**8 * U
    assert pool.count() == 5
    print("\nlocal anvil, whole transactions (stand-in verifier):")
    for k, g in table.items():
        print(f"  {k:36s} {g:>9,}")
