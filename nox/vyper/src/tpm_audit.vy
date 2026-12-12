# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The daily TPM audit
@notice Once per epoch of AUDIT_EPOCH blocks, anyone may open a TPM
        challenge, with no fee, on a machine drawn by draw weight from the
        seed of the first block of the epoch (block_mix.vy: its mix, proved
        by its header, then its hash; review T1), so a machine is checked
        even when no one challenges it, and in proportion to its weight on
        juries. The caller cannot choose the machine: the seed is fixed
        when the epoch opens. A machine found not genuine pays half its
        bond to the caller; that is what pays for the audit. The audit is
        open for the 256 blocks after the seed block; an epoch no one audits
        in time passes.
"""

uses: (tpm_state, tpm_challenges)

import tpm_state
import tpm_challenges
import block_mix

AUDIT_EPOCH: public(constant(uint256)) = 7200
AUDIT_TAG: constant(bytes32) = keccak256("NONOS.nox.audit.v1")

event Audited:
    epoch: indexed(uint256)
    machineId: indexed(bytes32)
    auditor: indexed(address)

audited: public(HashMap[uint256, bool])


@external
@nonreentrant
def audit(header: Bytes[block_mix.MAX_HEADER] = b"") -> bytes32:
    """
    @notice Opens the audit of this epoch: a TPM challenge with no fee on
            the machine the seed draws, with the caller as challenger.
    @param header The RLP header of the first block of the epoch, or empty
           after PROOF_BLOCKS.
    @return The jury panel id.
    @dev Reverts outside the 256 blocks after the first block of the epoch,
         if this epoch was audited, if no machine has draw weight, if the
         header is missing or wrong up to PROOF_BLOCKS, or is given after,
         or as `challenge` does on the drawn machine.
    """
    epoch: uint256 = block.number // AUDIT_EPOCH
    seed_block: uint256 = epoch * AUDIT_EPOCH
    assert block.number > seed_block and block.number <= seed_block + 256, "not the audit window"
    assert not self.audited[epoch], "audited"
    self.audited[epoch] = True
    weight: uint256 = staticcall tpm_state.bond.drawWeight()
    assert weight != 0, "no draw weight"
    seed: uint256 = convert(keccak256(abi_encode(AUDIT_TAG, block_mix._seed(seed_block, header), epoch)), uint256)
    mid: bytes32 = staticcall tpm_state.bond.sample(seed % weight)
    jid: bytes32 = tpm_challenges._open(mid, msg.sender, 0)
    log Audited(epoch=epoch, machineId=mid, auditor=msg.sender)
    return jid
