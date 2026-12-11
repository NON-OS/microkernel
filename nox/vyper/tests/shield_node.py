# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A local anvil node (Prague) spawned on localhost for the shielded pool
end-to-end tests, and a client that signs with anvil published development
key and talks raw JSON-RPC to it. Nothing leaves the machine."""

import json
import os
import shutil
import socket
import subprocess
import time
import urllib.request

import boa
from eth_abi import decode, encode
from eth_account import Account
from eth_hash.auto import keccak
from eth_utils import to_checksum_address

ANVIL = os.environ.get("NOX_ANVIL") or shutil.which("anvil")
# A node already running on this machine to use in place of a spawned one,
# such as the devnet node once tools/devnet.py has filled it: only a node at
# http://127.0.0.1:PORT, the one place tools/devnet.py sends to.
NODE = os.environ.get("NOX_SHIELD_NODE", "")
# the published development key of anvil (its default mnemonic), never funded anywhere real.
DEV_KEY = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80"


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


def spawn():
    """An anvil node on a free local port, and the client for it."""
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
    return proc, Node(f"http://127.0.0.1:{port}", DEV_KEY)


def attach(url):
    """The client for a running local node, refused for any other URL."""
    if not url.startswith("http://127.0.0.1:"):
        raise SystemExit(f"NOX_SHIELD_NODE={url}: only a local node at http://127.0.0.1:PORT")
    return Node(url, DEV_KEY)
