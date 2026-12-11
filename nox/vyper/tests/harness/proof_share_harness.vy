# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test harness only: the money module of the proof bounty initialised as
        NoxProofBounty initialises it, with its equal-shares payout and a
        setter of held funds callable, so the symbolic suite can check
        Bounty.lean `shares_amt` on the compiled code. Never deployed.
"""

import proof_state
import INoxBountyBond
import INoxBountyJury

initializes: proof_state

exports: (
    proof_state.credit,
    proof_state.totalCredit,
    proof_state.held,
    proof_state.treasury,
)


@deploy
def __init__(bond_: INoxBountyBond, jury_: INoxBountyJury, treasury_: address):
    proof_state.__init__(bond_, jury_, treasury_, 0)


@external
def seed(amount: uint256):
    proof_state.held = amount


@external
def share(amount: uint256, to: DynArray[address, 8]):
    proof_state._share(empty(bytes32), amount, to)
