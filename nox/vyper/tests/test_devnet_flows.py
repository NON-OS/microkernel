# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tools/devnet_flows.py, whole, on a devnet of its own: run only when
NOX_FORK_RPC names a mainnet endpoint and anvil, swtpm and tpm2-tools are on
PATH. The test starts anvil on a free local port as a fork of the devnet
block, runs the ten flows on it and stops it; the script fails on any
transaction the node refuses and on any book that does not balance, and
the facts it returns are held here. Nothing is sent to the endpoint: anvil
only reads the fork state from it."""

import os
import shutil
import socket
import subprocess
import sys
import time

import pytest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import devnet  # noqa: E402
import devnet_flows  # noqa: E402
import devnet_tpm  # noqa: E402

RPC = os.environ.get("NOX_FORK_RPC", "")
NEED = ([] if shutil.which("anvil") else ["anvil"]) + devnet_tpm.missing()
pytestmark = pytest.mark.skipif(not RPC or bool(NEED),
                                reason="NOX_FORK_RPC not set" if not RPC else "not on PATH: " + ", ".join(NEED))


@pytest.fixture
def node():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    proc = subprocess.Popen(["anvil", "--port", str(port), "--chain-id", str(devnet.CHAIN), "--hardfork", "osaka",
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


def test_the_ten_flows_run_on_a_fresh_devnet(node):
    f = devnet_flows.run(node)
    assert f["fake verdict"] == "not genuine: " + ", ".join(["silent"] * 5)
    assert f["tpm verdict"] == "genuine: " + ", ".join(["answered"] * 5)
    assert f["tpm machine"] == f["fresh id"] != f["fake machine"]
    assert f["challenger paid"] == str(devnet.BOND // 2)
    assert f["escrow orders"] == "confirmed, upheld by a jury, refused by a jury"
    assert f["wraps opened"] == "5 of 5"
    assert int(f["exit paid"]) >= devnet.BOND and int(f["rewards claimed"]) > 0
    # Four juries left 3 wei of their fee each, and the contracts burned it.
    assert int(f["supply before"]) - int(f["supply after"]) == int(f["flow 10 burned"]) == 12
