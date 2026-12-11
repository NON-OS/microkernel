# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""How the final $NOX takes a burn, on a fork of Ethereum mainnet (run only
with NOX_FORK_RPC; every write goes to the local EVM over the fork). A
transfer to address zero is refused (ERC20InvalidReceiver), so a fee sent
there would revert the call that burns it; `burn` lowers the balance and
the total supply by the amount, which is what nox_flow.burn calls (review
R1)."""

import os
import sys

import boa
import pytest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import deploy_plan  # noqa: E402

from fork import BLOCK, RPC, rpc_retry  # noqa: E402
pytestmark = pytest.mark.skipif(not RPC, reason="NOX_FORK_RPC not set")

NOX = deploy_plan.NOX_MAINNET
ZERO = "0x0000000000000000000000000000000000000000"
ABI = """[
 {"type":"function","name":"burn","stateMutability":"nonpayable",
  "inputs":[{"name":"value","type":"uint256"}],"outputs":[]},
 {"type":"function","name":"transfer","stateMutability":"nonpayable",
  "inputs":[{"name":"to","type":"address"},{"name":"value","type":"uint256"}],
  "outputs":[{"type":"bool"}]},
 {"type":"function","name":"totalSupply","stateMutability":"view","inputs":[],
  "outputs":[{"type":"uint256"}]},
 {"type":"function","name":"balanceOf","stateMutability":"view",
  "inputs":[{"name":"who","type":"address"}],"outputs":[{"type":"uint256"}]}
]"""
FEE = 10**17


def token():
    boa.fork(RPC, block_identifier=BLOCK, allow_dirty=True)
    return boa.loads_abi(ABI).at(NOX)


@rpc_retry
def test_the_final_nox_refuses_a_transfer_to_address_zero_and_burns():
    t = token()
    # The staking contract holds $NOX at every recent block.
    holder = "0xa94d6009790Ba13597A1E1b7cF4e1531eA513613"
    assert t.balanceOf(holder) >= 2 * FEE
    with boa.env.prank(holder):
        with boa.reverts():
            t.transfer(ZERO, FEE)
    supply, held = t.totalSupply(), t.balanceOf(holder)
    with boa.env.prank(holder):
        t.burn(FEE)
    assert t.totalSupply() == supply - FEE
    assert t.balanceOf(holder) == held - FEE
