# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxQuoteCheck against a real P256VERIFY (EIP-7951 at 0x100), run only
when NOX_ANVIL_RPC names a local anvil node started with a hardfork that
has it (anvil --hardfork osaka). The Python EVM of the other tests has no
P256VERIFY and checks quotes on tests/p256.py stand-in; here the compiled
NoxQuoteCheck is deployed on the node from one of its own development
accounts and the quote path runs on the node precompile: a quote signed
by the attestation key passes, and the same quote with its signature,
challenge, release or posture changed is refused. Started with a hardfork
that has no P256VERIFY (anvil --hardfork prague), the same signed quote is
refused. Every write goes to that local node; the URL must be 127.0.0.1."""

import hashlib
import json
import os
import sys
import time
import urllib.request

import pytest
from eth_abi import decode, encode
from eth_hash.auto import keccak

import p256
from bond_kit import DIGEST, POSTURE, Kit, bound
from test_bond_tpm import quote

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import deploy_plan  # noqa: E402

URL = os.environ.get("NOX_ANVIL_RPC", "")
pytestmark = pytest.mark.skipif(not URL, reason="NOX_ANVIL_RPC not set")
POSTURE_T = "(bytes32,bytes32,uint8,bool,uint32,uint32)"
ARGS = ["bytes32", "bytes32", "bytes32", "bytes32", POSTURE_T, "bytes", "bytes32", "bytes32"]
NO_P256 = {"prague", "cancun", "shanghai", "paris", "london", "berlin"}
SIG = "check(bytes32,bytes32,bytes32,bytes32,%s,bytes,bytes32,bytes32)" % POSTURE_T


def rpc(method, *params):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": list(params)})
    req = urllib.request.Request(URL, body.encode(), {"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.load(r)


def checked(at, args):
    data = keccak(SIG.encode())[:4] + encode(ARGS, args)
    out = rpc("eth_call", {"to": at, "data": "0x" + data.hex()}, "latest")
    return "result" in out and decode(["bool"], bytes.fromhex(out["result"][2:]))[0]


def test_the_quote_check_runs_on_a_real_p256_precompile():
    assert URL.startswith("http://127.0.0.1:"), "only a local node"
    me = rpc("eth_accounts")["result"][0]
    code = "0x" + deploy_plan.compiled("NoxQuoteCheck", "bytecode").removeprefix("0x")
    tx = rpc("eth_sendTransaction", {"from": me, "data": code, "gas": hex(5_000_000)})["result"]
    receipt = None
    for _ in range(50):
        receipt = rpc("eth_getTransactionReceipt", tx).get("result")
        if receipt:
            break
        time.sleep(0.1)
    assert receipt and int(receipt["status"], 16) == 1
    at = receipt["contractAddress"]

    priv, x, y = p256.keypair(500)
    image = Kit.image_of(None, DIGEST)
    challenge = hashlib.sha256(b"nonos.anvil.challenge").digest()
    q = quote(bound(challenge, POSTURE), digest=DIGEST)
    r, s = p256.sign(priv, hashlib.sha256(q).digest())
    good = [x, y, image, challenge, POSTURE, q, r, s]
    vector = hashlib.sha256(q).digest() + r + s + x + y
    fork = rpc("anvil_nodeInfo")["result"]["hardFork"].lower()
    if fork in NO_P256:
        # No P256VERIFY: the precompile address answers nothing, and the
        # signed quote is refused, so such a chain admits no machine.
        out = rpc("eth_call", {"to": "0x" + "00" * 18 + "0100", "data": "0x" + vector.hex()}, "latest")
        assert out["result"] in ("0x", "0x" + "00" * 32), fork
        assert not checked(at, good), f"a quote passed on {fork}, which has no P256VERIFY"
        return
    assert checked(at, good)

    bad_s = (int.from_bytes(s, "big") ^ 1).to_bytes(32, "big")
    other = [b"\x01" * 32, POSTURE[1], 2, True, 0, 0]
    for i, v in [(7, bad_s), (3, b"\x02" * 32), (2, b"\x03" * 32), (4, tuple(other))]:
        args = list(good)
        args[i] = v
        assert not checked(at, args), f"argument {i} changed"

    out = rpc("eth_call", {"to": "0x" + "00" * 18 + "0100", "data": "0x" + vector.hex()}, "latest")
    assert int(out["result"], 16) == 1, "the node's own P256VERIFY"
