# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title proof_seal
@notice Hidden tests sealed to the drawn jurors. Each machine operator
        publishes an X25519 key. Once a panel is drawn, the poster wraps the
        vault key to the key of each juror and posts the five wraps before the
        the commit window closes of the panel; only those jurors can open the tests,
        and the key is never published. An appeal panel is sealed the same
        way. The contract cannot read a wrap; a juror that cannot open its
        own votes bit SEAL_FAILED_BIT, and a majority for it is the
        the default of the poster. No NOX moves here.
"""

uses: proof_state
import proof_state
from . import INoxBountyJury

# Emitted when the operator of a machine publishes its seal key.
event SealKeySet:
    machineId: indexed(bytes32)
    key: bytes32

# Emitted when the poster seals the vault key to a drawn panel.
event Sealed:
    bountyId: indexed(bytes32)
    panelId: indexed(bytes32)
    jurors: bytes32[5]
    keys: bytes32[5]
    wrap0: Bytes[80]
    wrap1: Bytes[80]
    wrap2: Bytes[80]
    wrap3: Bytes[80]
    wrap4: Bytes[80]


@external
def setSealKey(machineId: bytes32, key: bytes32):  # own record: the caller machine key
    """
    @notice Publishes the X25519 key the wraps of a machine are made to.
    @param machineId The machine; the caller is its operator.
    @param key the X25519 public key of the machine.
    @dev Reverts if the caller is not the operator of the machine.
    """
    assert staticcall proof_state.bond.operatorOf(machineId) == msg.sender, "not operator"
    proof_state.sealKey[machineId] = key
    log SealKeySet(machineId=machineId, key=key)


# Vyper has no static array of Bytes, so the five wraps are a tuple of five,
# which the ABI encodes exactly as bytes[5]. The selector of the OS for
# seal(bytes32,bytes32,bytes[5]) reaches _seal through NoxProofBounty
# __default__.
WRAPS: constant(uint256) = 5


@internal
@pure
def _wrap_ok(wrap: Bytes[80], key: bytes32) -> bool:
    if key == empty(bytes32):
        return len(wrap) == 0
    return len(wrap) == proof_state.WRAP_LEN


@internal
def _seal(bountyId: bytes32, panelId: bytes32,
          wrapped: (Bytes[80], Bytes[80], Bytes[80], Bytes[80], Bytes[80])):
    b: proof_state.Bounty = proof_state.bounties[bountyId]
    assert b.sealedTests, "not sealed tests"
    assert msg.sender == b.poster, "not poster"
    assert b.state == proof_state.JUDGING, "wrong state"
    assert panelId == b.juryId or staticcall proof_state.jury.appealOf(panelId) == b.juryId, \
        "not its panel"
    assert proof_state.sealOf[panelId] == empty(bytes32), "already sealed"
    p: INoxBountyJury.Panel = staticcall proof_state.jury.panelOf(panelId)
    assert p.state == proof_state.PANEL_DRAWN, "not its panel"
    assert block.timestamp < convert(p.commitEnd, uint256), "too late"
    keys: bytes32[WRAPS] = empty(bytes32[WRAPS])
    for i: uint256 in range(WRAPS):
        keys[i] = proof_state.sealKey[p.jurors[i]]
    assert self._wrap_ok(wrapped[0], keys[0]), "bad wrap"
    assert self._wrap_ok(wrapped[1], keys[1]), "bad wrap"
    assert self._wrap_ok(wrapped[2], keys[2]), "bad wrap"
    assert self._wrap_ok(wrapped[3], keys[3]), "bad wrap"
    assert self._wrap_ok(wrapped[4], keys[4]), "bad wrap"
    proof_state.sealOf[panelId] = keccak256(abi_encode(wrapped))
    log Sealed(bountyId=bountyId, panelId=panelId, jurors=p.jurors, keys=keys,
               wrap0=wrapped[0], wrap1=wrapped[1], wrap2=wrapped[2], wrap3=wrapped[3],
               wrap4=wrapped[4])


@external
def seal(bountyId: bytes32, panelId: bytes32,
         wrapped: (Bytes[80], Bytes[80], Bytes[80], Bytes[80], Bytes[80])):
    """
    @notice Seals the vault key of a sealed-tests bounty to a drawn panel, once
            per panel: wrap i is the key wrapped to juror the seal key of i,
            WRAP_LEN bytes, or empty for a juror with no key. The calldata
            of seal(bytes32,bytes32,bytes[5]) is the same and is served too.
    @param bountyId The bounty.
    @param panelId The first panel of the bounty or its appeal panel.
    @param wrapped The five wraps, in seat order.
    @dev Reverts if the bounty has no sealed tests, the caller is not its
         poster, it is not judging, the panel is not its own or not drawn,
         the commit window of the panel has closed, the panel is sealed already,
         or a wrap has the wrong length.
    """
    self._seal(bountyId, panelId, wrapped)
