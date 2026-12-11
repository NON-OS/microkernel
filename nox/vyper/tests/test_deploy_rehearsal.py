# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tools/deploy_rehearsal.py, whole, on an anvil fork of its own: run only
when NOX_FORK_RPC names a mainnet endpoint and anvil and cast are on PATH.
The runbook commands plan the set, the thirteen cast lines send it to the
local node, and the checks on each side pass. Nothing is sent to the
endpoint: anvil only reads the fork state from it."""

import json
import os
import shutil
import socket
import subprocess
import sys
import time

import pytest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import deploy_plan  # noqa: E402
import deploy_rehearsal  # noqa: E402
import devnet  # noqa: E402

RPC = os.environ.get("NOX_FORK_RPC", "")
NEED = [t for t in ("anvil", "cast") if not shutil.which(t)]
pytestmark = pytest.mark.skipif(not RPC or bool(NEED),
                                reason="NOX_FORK_RPC not set" if not RPC else "not on PATH: " + ", ".join(NEED))


@pytest.fixture
def node():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    proc = subprocess.Popen(["anvil", "--port", str(port), "--chain-id", str(devnet.CHAIN),
                             "--fork-url", RPC, "--fork-block-number", str(devnet.FORK_BLOCK)],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    url = f"http://127.0.0.1:{port}"
    try:
        for _ in range(300):
            try:
                devnet.Node(url)("eth_chainId")
                break
            except OSError:
                time.sleep(0.2)
        yield url
    finally:
        proc.terminate()
        proc.wait()


def test_the_runbook_lands_the_set_as_planned(node, tmp_path):
    s = deploy_rehearsal.run(node, str(tmp_path))
    assert s["before"] == {"deployer_nonce": 0, "addresses_empty": 13, "token": "passed",
                           "block": devnet.FORK_BLOCK, "chain_id": devnet.CHAIN}
    assert (s["transactions"], s["self_check"], s["pins"]) == (13, 45, 13)
    assert list(s["addresses"]) == deploy_plan.ORDER
    assert sorted(s["blocks"].values()) == list(range(devnet.FORK_BLOCK + 1, devnet.FORK_BLOCK + 14))
    with open(tmp_path / "send" / "SHA3SUMS") as f:
        assert len(f.read().splitlines()) == 13
    with open(tmp_path / "AFTER.json") as f:
        assert [p["contract"] for p in json.load(f)["pins"]] == deploy_plan.ORDER


def test_a_node_that_is_not_local_is_refused():
    with pytest.raises(SystemExit, match="only a local node"):
        deploy_rehearsal.run("https://example.org", "unused")
