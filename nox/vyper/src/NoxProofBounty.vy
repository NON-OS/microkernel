# pragma version 0.4.3
# pragma optimize codesize
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NoxProofBounty
@notice A reward behind a sealed Lean theorem statement, or behind hidden
        tests sealed to the drawn jurors: bonded machines commit to work,
        reveal it, and a jury re-checks each claim. The reward pays only
        for work that passes. Pull payouts only. No owner, admin, pause,
        guardian, timelock, proxy, setter or upgrade path: the bond, the
        jury, the treasury and the jury fee are fixed at deployment.
        Specification: formal/Formal/Nox/Bounty.lean, BountyInv.lean,
        BountyRun.lean; reference nox/package/contracts/src/NoxProofBounty.sol
        and spec/PROOF-BOUNTY.md, without its timelock, guardian, pause and
        setJuryFee.
"""

from ethereum.ercs import IERC20
import nox_flow
import proof_state
import proof_claims
import proof_judging
import proof_seal
from . import INoxBountyBond
from . import INoxBountyJury

initializes: nox_flow
initializes: proof_state
initializes: proof_claims[proof_state := proof_state, nox_flow := nox_flow]
initializes: proof_judging[proof_state := proof_state]
initializes: proof_seal[proof_state := proof_state]

exports: (
    nox_flow.nox,
    proof_state.bond,
    proof_state.jury,
    proof_state.treasury,
    proof_state.juryFee,
    proof_state.totalCredit,
    proof_state.held,
    proof_state.postNonce,
    proof_state.bountyOfJury,
    proof_state.credit,
    proof_state.sealKey,
    proof_state.sealOf,
    proof_claims.post,
    proof_claims.postSealed,
    proof_claims.commit,
    proof_claims.reveal,
    proof_judging.judge,
    proof_judging.onVerdict,
    proof_seal.setSealKey,
    proof_seal.seal,
)

# Emitted when an account withdraws its credit.
event CreditWithdrawn:
    account: indexed(address)
    to: indexed(address)
    amount: uint256


@deploy
def __init__(bond_: INoxBountyBond, jury_: INoxBountyJury, treasury_: address,
             jury_fee: uint256):
    nox_flow.__init__(IERC20(staticcall bond_.nox()))
    proof_state.__init__(bond_, jury_, treasury_, jury_fee)


@external
@nonreentrant
def withdrawCredit(to: address):
    """
    @notice Sends the whole credit of the caller to `to`.
    @param to The recipient of the NOX.
    @dev Reverts if `to` is the zero address, the caller has no credit, or
         the transfer fails or moves a different amount.
    """
    assert to != empty(address), "zero address"
    amount: uint256 = proof_state.credit[msg.sender]
    assert amount != 0, "nothing to withdraw"
    proof_state.credit[msg.sender] = 0
    proof_state.totalCredit -= amount
    nox_flow.send(to, amount)
    log CreditWithdrawn(account=msg.sender, to=to, amount=amount)


# seal(bytes32,bytes32,bytes[5]), the call of the OS (settle_proto kind 31).
SEAL_BYTES5: constant(bytes4) = 0x58df6d38


@internal
@view
def _wrap(head: uint256, k: uint256) -> Bytes[80]:
    """Wrap k of the bytes[5] whose tail starts at calldata byte `head`: a
    wrap is empty or exactly WRAP_LEN bytes, any other length is refused as
    `seal` refuses it. Reading past the calldata reverts."""
    at: uint256 = head + convert(slice(msg.data, head + 32 * k, 32), uint256)
    n: uint256 = convert(slice(msg.data, at, 32), uint256)
    if n == 0:
        return b""
    assert n == proof_state.WRAP_LEN, "bad wrap"
    return slice(msg.data, at + 32, 80)


@external
def __default__():
    """
    @notice Serves seal(bytes32,bytes32,bytes[5]), the call of the OS, whose
            calldata is `seal`; any other call reverts. Takes no ETH.
    @dev Reverts if the selector is not 0x58df6d38, the calldata is
         malformed, or for every reason `seal` reverts.
    """
    assert len(msg.data) >= 100, "no such function"
    assert convert(slice(msg.data, 0, 4), bytes4) == SEAL_BYTES5, "no such function"
    head: uint256 = 4 + convert(slice(msg.data, 68, 32), uint256)
    proof_seal._seal(convert(slice(msg.data, 4, 32), bytes32),
                     convert(slice(msg.data, 36, 32), bytes32),
                     (self._wrap(head, 0), self._wrap(head, 1), self._wrap(head, 2),
                      self._wrap(head, 3), self._wrap(head, 4)))


@external
@view
def bountyOf(bountyId: bytes32) -> proof_state.Bounty:
    """
    @notice Returns the record of a bounty.
    @param bountyId The bounty id.
    @return The record, all zero for an unknown bounty.
    """
    return proof_state.bounties[bountyId]


@external
@pure
def SUBJECT_PROOF() -> uint8:
    """
    @notice Returns the jury subject kind of a proof bounty.
    @return 5.
    """
    return proof_state.SUBJECT_PROOF


@external
@pure
def MAX_CLAIMS() -> uint8:
    """
    @notice Returns the most claims a bounty takes.
    @return 8; a sealed-tests bounty takes one fewer.
    """
    return proof_state.MAX_CLAIMS


@external
@pure
def MIN_REVEAL() -> uint64:
    """
    @notice Returns the shortest reveal window.
    @return 86,400 seconds.
    """
    return proof_state.MIN_REVEAL


@external
@pure
def SEAL_FAILED_BIT() -> uint8:
    """
    @notice Returns the vote bit that says a sealed key did not open the tests.
    @return 7.
    """
    return proof_state.SEAL_FAILED_BIT


@external
@pure
def WRAP_LEN() -> uint256:
    """
    @notice Returns the length of a wrapped vault key.
    @return 80 bytes.
    """
    return proof_state.WRAP_LEN
