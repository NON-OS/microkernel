# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""End to end on a local anvil node (Prague): NOX v2 at its real snapshot
supply, the pool, and a user who deposits ETH and NOX, transfers privately
and withdraws both to addresses that hold nothing. Every step is a real
signed transaction sent over JSON-RPC to the node, and each receipt gas
is recorded. Nothing leaves the machine: the node is spawned here, on
localhost, with the published development accounts of anvil. Skipped unless
anvil is found (NOX_ANVIL, or anvil on PATH). The verifier is the stand-in
that accepts keccak256 of the 66 public words, until NON-OS/STARKs ships
it. Run with -s to print the gas table."""

import json
import os
import shutil
import socket
import subprocess
import time
import urllib.request

import boa
import pytest
from eth_abi import decode, encode
from eth_account import Account
from eth_hash.auto import keccak
from eth_utils import to_checksum_address

import shield_kit as K
import shield_poseidon as pos
import shield_record as sr
from conftest import HERE

ANVIL = os.environ.get("NOX_ANVIL") or shutil.which("anvil")
# the published development key of anvil (its default mnemonic), never funded anywhere real.
DEV_KEY = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80"
SUPPLY = 795_461_437_198_953_677_663_408_004  # the supply of the old token at the snapshot block
U = sr.UNIT

pytestmark = pytest.mark.skipif(not ANVIL, reason="anvil not installed")


class Node:
    def __init__(self, url, key):
        self.url, self.acct, self.id = url, Account.from_key(key), 0
        self.chain_id = int(self.rpc("eth_chainId"), 16)

    def rpc(self, method, *params):
        self.id += 1
        body = json.dumps({"jsonrpc": "2.0", "id": self.id, "method": method, "params": list(params)}).encode()
        req = urllib.request.Request(self.url, body, {"Content-Type": "application/json"})
        out = json.loads(urllib.request.urlopen(req).read())
        if "error" in out:
            raise RuntimeError(out["error"])
        return out["result"]

    def send(self, to, data, value=0):
        nonce = int(self.rpc("eth_getTransactionCount", self.acct.address, "pending"), 16)
        tx = {"chainId": self.chain_id, "nonce": nonce, "to": to and to_checksum_address(to), "data": data, "value": value, "gas": 10_000_000,
              "maxFeePerGas": 10**10, "maxPriorityFeePerGas": 10**9, "type": 2}
        h = self.rpc("eth_sendRawTransaction", "0x" + self.acct.sign_transaction(tx).raw_transaction.hex())
        receipt = None
        for _ in range(200):  # the local node mines at once; its receipt lands within milliseconds
            receipt = self.rpc("eth_getTransactionReceipt", h)
            if receipt:
                break
            time.sleep(0.01)
        assert receipt and receipt["status"] == "0x1", receipt
        return receipt

    def deploy(self, path, types, args):
        c = boa.load_partial(path)
        code = c.compiler_data.bytecode + encode(types, args)
        return self.send(None, "0x" + code.hex())["contractAddress"]

    def call(self, to, sig, types, args, out):
        data = "0x" + keccak(sig.encode())[:4].hex() + encode(types, args).hex()
        return decode(out, bytes.fromhex(self.rpc("eth_call", {"to": to, "data": data}, "latest")[2:]))

    def tx(self, to, sig, types, args, value=0):
        return self.send(to, "0x" + keccak(sig.encode())[:4].hex() + encode(types, args).hex(), value)


@pytest.fixture(scope="module")
def node():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    proc = subprocess.Popen([ANVIL, "--port", str(port), "--hardfork", "prague", "--silent"])
    for _ in range(100):
        try:
            socket.create_connection(("127.0.0.1", port), timeout=0.1).close()
            break
        except OSError:
            time.sleep(0.1)
    try:
        yield Node(f"http://127.0.0.1:{port}", DEV_KEY)
    finally:
        proc.terminate()
        proc.wait()


def test_lone_transfer_end_to_end(node):
    me = node.acct.address
    v = node.deploy(os.path.join(HERE, "harness", "shield_verifier_stub.vy"), [], [])
    nox = node.deploy(os.path.join(K.SRC, "NoxToken.vy"), ["string", "string", "uint8", "uint256", "address"],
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
        roots.append(rec[64:96])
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
    carries, and every root it computes equal to those of the pool."""
    me = node.acct.address
    v = node.deploy(os.path.join(HERE, "harness", "shield_verifier_stub.vy"), [], [])
    codehash = keccak(bytes.fromhex(node.rpc("eth_getCode", v, "latest")[2:]))
    nox = node.deploy(os.path.join(K.SRC, "NoxToken.vy"), ["string", "string", "uint8", "uint256", "address"],
                      ["NOX", "NOX", 18, SUPPLY, me])
    pool = node.deploy(os.path.join(K.SRC, "NoxShieldPool.vy"), ["address", "bytes32", "address"],
                       [v, codehash, nox])
    pool_b, me_b, roots, sent = bytes.fromhex(pool[2:]), bytes.fromhex(me[2:]), [K.EMPTY_ROOT], []
    honest = pos.Tree()
    for k in range(6):
        n = len(roots) - 1
        kw = {"amount_in": 10**9, "counterparty": me_b} if k == 0 else {}
        cms = [K.word(), K.word(), K.word()]
        rec = sr.encode({"insert_index": n, "root_index": max(0, n - 2), "new_root": honest.insert(*cms),
                         "nf0": K.word(), "nf1": K.word(), "cm0": cms[0], "cm1": cms[1], "cm2": cms[2],
                         "fee": 0, "tip": 0,
                         "amount_in": 0, "amount_out": 0, "asset": bytes(20), "counterparty": bytes(20),
                         "notes": os.urandom(sr.NOTES), **kw})
        words = sr.public_words(rec, node.chain_id, pool_b, me_b, roots[n], roots[max(0, n - 2)])
        node.tx(pool, "settle(bytes,bytes,address)", ["bytes", "bytes", "address"],
                [rec, sr.stand_in_proof(words), me], 10**9 * U if k == 0 else 0)
        roots.append(rec[64:96])
        sent.append(rec)

    # A fresh wallet: only the node logs and transactions from here on.
    topic = "0x" + keccak(b"Transfer(uint256,bytes32)").hex()
    logs = node.rpc("eth_getLogs", {"address": pool, "fromBlock": "0x0", "toBlock": "latest", "topics": [topic]})
    rebuilt, rebuilt_roots = [], [node.call(pool, "root(uint256)", ["uint256"], [0], ["bytes32"])[0]]
    for log in logs:
        tx = node.rpc("eth_getTransactionByHash", log["transactionHash"])
        record, _, _ = decode(["bytes", "bytes", "address"], bytes.fromhex(tx["input"][10:]))
        assert int(log["topics"][1], 16) == len(rebuilt), "events arrive in index order"
        assert keccak(record) == bytes.fromhex(log["data"][2:]), "calldata is the record the pool accepted"
        rebuilt.append(record)
        rebuilt_roots.append(record[64:96])
    assert rebuilt == sent
    tree = pos.Tree()
    assert tree.root() == rebuilt_roots[0]
    for i, record in enumerate(rebuilt):
        assert tree.insert(record[160:192], record[192:224], record[224:256]) == rebuilt_roots[i + 1]
    count = node.call(pool, "count()", [], [], ["uint256"])[0]
    assert count == len(rebuilt)
    for i in range(count + 1):
        assert node.call(pool, "root(uint256)", ["uint256"], [i], ["bytes32"])[0] == rebuilt_roots[i]
    for record in rebuilt:
        for nf in (record[96:128], record[128:160]):
            assert node.call(pool, "spent(bytes32)", ["bytes32"], [nf], ["bool"])[0]
