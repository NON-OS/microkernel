# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""block_mix.vy: the seed of a draw is the RANDAO mix of its block, read from
a header that hashes to the block hash, up to PROOF_BLOCKS after the block,
and the block hash after that, with no header (review J10, T1).

The parse is held to an independent RLP decoder on headers of every layout
from London on, with any mix and extra data; a header that is not a whole
post-merge header is refused. The window is held block by block. On anvil,
for each hardfork from Cancun on, the harness deployed on the node takes
the header tools/block_header.py builds from the node JSON for a block the
node mined, and gives the mix the node reports; with NOX_FORK_RPC set, the
same holds of mainnet headers read through a local fork. The node answers
recorded in userland/nonos_eth_rpc/tests/fixtures/headers, which the OS
encoder (header_rlp) is held to, give the same headers here."""

import json
import os
import shutil
import socket
import subprocess
import sys
import time
import urllib.request

import boa
import pytest
import rlp as ref_rlp
from eth_abi import decode, encode
from eth_utils import keccak
from hypothesis import given, settings
from hypothesis import strategies as st

from conftest import load
from mix_kit import PROOF_BLOCKS, header, set_hash

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import block_header  # noqa: E402

N = 400
HEADERS = os.path.join(os.path.dirname(__file__), "..", "..", "..", "userland", "nonos_eth_rpc",
                       "tests", "fixtures", "headers")


@pytest.fixture
def mix():
    if boa.env.evm.patch.block_number < N + 1:
        boa.env.time_travel(blocks=N + 1 - boa.env.evm.patch.block_number)
    return load("block_mix_harness.vy")


@settings(max_examples=60, deadline=None)
@given(st.binary(min_size=32, max_size=32), st.binary(max_size=32),
       st.sampled_from([16, 20, 21, 22, 24]), st.integers(0, 2**64))
def test_the_mix_is_field_13_of_any_layout(m, extra, fields, n):
    h = load("block_mix_harness.vy")
    hd = header(n, m, extra=extra, fields=fields)
    decoded = ref_rlp.decode(hd)
    assert len(decoded) == fields and decoded[13] == m and decoded[7] == b""
    assert h.parse(hd) == m


@pytest.mark.parametrize("bad,why", [
    (lambda: header(5, b"\x01" * 32, difficulty=1), "difficulty"),
    (lambda: header(5, b"\x01" * 32, mix_len=31), "header"),
    (lambda: header(5, b"\x01" * 32) + b"\x00", "header"),
    (lambda: header(5, b"\x01" * 32)[:-1], "header"),
    (lambda: header(5, b"\x01" * 32, fields=13), "header"),
    (lambda: block_header.rlp([b"\x01" * 32] * 3), "header"),
    (lambda: b"", "header"),
])
def test_a_header_that_is_not_a_whole_post_merge_header_is_refused(mix, bad, why):
    with boa.reverts(why):
        mix.parse(bad())


def test_the_window_takes_the_mix_then_only_the_hash(mix):
    n = boa.env.evm.patch.block_number - 1
    hd = header(n, keccak(b"the mix"))
    set_hash(n, keccak(hd))
    assert mix.seed(n, hd) == keccak(b"the mix")
    with boa.reverts("no proof"):
        mix.seed(n, b"")
    with boa.reverts("no proof"):
        mix.seed(n, header(n, keccak(b"another mix")))
    boa.env.time_travel(blocks=PROOF_BLOCKS - 1)
    set_hash(n, keccak(hd))
    assert mix.seed(n, hd) == keccak(b"the mix")
    boa.env.time_travel(blocks=1)
    set_hash(n, keccak(hd))
    with boa.reverts("proof too late"):
        mix.seed(n, hd)
    assert mix.seed(n, b"") == keccak(hd)


def test_the_recorded_node_answers_give_their_mix(mix):
    names = sorted(os.listdir(HEADERS))
    assert len(names) == 5 and sum(n.startswith("mainnet_") for n in names) == 2
    for name in names:
        with open(os.path.join(HEADERS, name)) as f:
            block = json.load(f)
        hd = block_header.encode(block)
        assert mix.parse(hd) == bytes.fromhex(block["mixHash"][2:]), name


def rpc(url, method, *params):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": list(params)})
    req = urllib.request.Request(url, body.encode(), {"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=60) as r:
        out = json.load(r)
    assert "error" not in out, out
    return out["result"]


def anvil(*args):
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    proc = subprocess.Popen(["anvil", "--port", str(port), "--silent", *args],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    url = f"http://127.0.0.1:{port}"
    for _ in range(300):
        try:
            rpc(url, "eth_chainId")
            return proc, url
        except OSError:
            time.sleep(0.2)
    proc.terminate()
    raise AssertionError("anvil did not start")


@pytest.mark.skipif(not shutil.which("anvil"), reason="anvil not on PATH")
@pytest.mark.parametrize("fork", ["cancun", "prague", "osaka"])
def test_a_node_header_proves_its_mix_on_the_node(fork):
    proc, url = anvil("--hardfork", fork)
    try:
        me = rpc(url, "eth_accounts")[0]
        code = "0x" + load("block_mix_harness.vy").compiler_data.bytecode.hex()
        rpc(url, "eth_sendTransaction", {"from": me, "data": code, "gas": hex(3_000_000)})
        rpc(url, "anvil_mine", hex(3))
        at = None
        for b in range(1, 4):
            for tx in rpc(url, "eth_getBlockByNumber", hex(b), True)["transactions"]:
                at = at or rpc(url, "eth_getTransactionReceipt", tx["hash"])["contractAddress"]
        n = int(rpc(url, "eth_blockNumber"), 16) - 1
        block = rpc(url, "eth_getBlockByNumber", hex(n), False)
        hd = block_header.encode(block)
        data = keccak(b"seed(uint256,bytes)")[:4] + encode(["uint256", "bytes"], [n, hd])
        out = rpc(url, "eth_call", {"to": at, "data": "0x" + data.hex()}, "latest")
        assert decode(["bytes32"], bytes.fromhex(out[2:]))[0] == bytes.fromhex(block["mixHash"][2:])
        bad = keccak(b"seed(uint256,bytes)")[:4] + encode(["uint256", "bytes"], [n - 1, hd])
        body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "eth_call",
                           "params": [{"to": at, "data": "0x" + bad.hex()}, "latest"]})
        req = urllib.request.Request(url, body.encode(), {"Content-Type": "application/json"})
        with urllib.request.urlopen(req, timeout=60) as r:
            assert "error" in json.load(r), "a header proves only its own block"
    finally:
        proc.terminate()
        proc.wait()


@pytest.mark.skipif(not os.environ.get("NOX_FORK_RPC") or not shutil.which("anvil"),
                    reason="NOX_FORK_RPC not set or anvil not on PATH")
def test_mainnet_headers_hash_to_their_hash_and_give_their_mix():
    sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
    import devnet
    proc, url = anvil("--fork-url", os.environ["NOX_FORK_RPC"],
                      "--fork-block-number", str(devnet.FORK_BLOCK))
    try:
        h = load("block_mix_harness.vy")
        for n in (devnet.FORK_BLOCK - 1, devnet.FORK_BLOCK):
            block = rpc(url, "eth_getBlockByNumber", hex(n), False)
            hd = block_header.encode(block)
            assert h.parse(hd) == bytes.fromhex(block["mixHash"][2:])
    finally:
        proc.terminate()
        proc.wait()
