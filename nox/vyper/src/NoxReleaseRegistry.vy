# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NoxReleaseRegistry
@notice Release digests anchored on chain, and bonded machines attesting
        that they rebuilt a release reproducibly to a digest. A release is
        accepted (`reproduced`) when QUORUM independent machines attested it
        and no challenge stands through their windows, or when a jury upheld
        it; a release is withdrawn only by a challenge a jury finds proves it
        does not reproduce, which slashes its attesters. No owner, no pause,
        no fee setter: the jury fee and the stake are fixed at deployment.
        Pull payouts only.
"""

from ethereum.ercs import IERC20
import nox_flow
import registry_state
import registry_anchors
import registry_challenges
from . import INoxRegistryBond
from . import INoxJuryOpen

initializes: nox_flow
initializes: registry_state
initializes: registry_anchors[registry_state := registry_state]
initializes: registry_challenges[registry_state := registry_state, nox_flow := nox_flow]

exports: (
    registry_anchors.publish,
    registry_anchors.attest,
    registry_anchors.releaseLock,
    registry_anchors.reproduced,
    registry_challenges.challenge,
    registry_challenges.onVerdict,
    registry_state.bond,
    registry_state.jury,
    registry_state.treasury,
    registry_state.juryFee,
    registry_state.stake,
    registry_state.held,
    registry_state.totalCredit,
    registry_state.credit,
    registry_state.anchors,
    registry_state.attestations,
    registry_state.windowEnd,
    registry_state.claimOfJury,
    registry_state.challenges,
)

# Emitted when an account withdraws its credit.
event CreditWithdrawn:
    account: indexed(address)
    to: indexed(address)
    amount: uint256


@deploy
def __init__(bond_: INoxRegistryBond, jury_: INoxJuryOpen, treasury_: address,
             jury_fee: uint256, stake_: uint256):
    nox_flow.__init__(IERC20(staticcall bond_.nox()))
    registry_state.__init__(bond_, jury_, treasury_, jury_fee, stake_)


@external
@view
def claimOf(claimId: bytes32) -> registry_state.Claim:
    """
    @notice Returns a claim: a digest attested for an anchor, its attesters
            and its challenge, if any.
    @param claimId keccak256(abi_encode(anchorId, digest)).
    @return The claim record, all zero if no machine attested the digest.
    """
    return registry_state.claims[claimId]


@external
@nonreentrant
def withdrawCredit(to: address):
    """
    @notice Sends the whole credit of the caller to `to`.
    @param to The recipient of the NOX.
    @dev Reverts if `to` is the zero address or the caller has no credit.
    """
    assert to != empty(address), "zero address"
    amount: uint256 = registry_state.credit[msg.sender]
    assert amount != 0, "nothing to withdraw"
    registry_state.credit[msg.sender] = 0
    registry_state.totalCredit -= amount
    nox_flow.send(to, amount)
    log CreditWithdrawn(account=msg.sender, to=to, amount=amount)
