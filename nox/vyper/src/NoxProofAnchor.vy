# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NoxProofAnchor
@notice Records the block by which a 32-byte hash existed, under a kind and
        a scope (docs/nox/os-contracts.md, piece 8). Kind 1, the only kind,
        is a release proof anchor: one proof container root of a schema 3
        release, scoped to its listing id. Anyone may anchor. The first
        anchoring of a (hash, kind, scope) triple is kept; a later one
        changes nothing and emits nothing. An anchor proves the hash
        existed by that block, not who made it; the event names the sender
        for readers who need it. No NOX moves. No owner, admin, pause,
        setter or upgrade path; a further kind is a new deployment.
"""

# Kind 1: a release proof anchor, scoped to a listing id.
RELEASE_PROOF: public(constant(uint8)) = 1


# Emitted on the first anchoring of a triple only.
event Anchored:
    anchor: indexed(bytes32)
    kind: indexed(uint8)
    scope: indexed(bytes32)
    sender: address


anchors: HashMap[bytes32, HashMap[uint8, HashMap[bytes32, uint64]]]


@external
def anchor(anchor: bytes32, kind: uint8, scope: bytes32):
    """
    @notice Anchors `anchor` under `kind` and `scope` at this block, unless
            the triple is already anchored, in which case nothing changes.
    @param anchor The hash anchored.
    @param kind the kind of the anchor; only RELEASE_PROOF is defined.
    @param scope What the anchor belongs to: for kind 1, the listing id.
    @dev Reverts if `anchor` is zero or `kind` is not RELEASE_PROOF.
    """
    assert anchor != empty(bytes32), "zero anchor"
    assert kind == RELEASE_PROOF, "unknown kind"
    if self.anchors[anchor][kind][scope] != 0:
        return
    self.anchors[anchor][kind][scope] = convert(block.number, uint64)
    log Anchored(anchor=anchor, kind=kind, scope=scope, sender=msg.sender)


@external
@view
def anchoredAt(anchor: bytes32, kind: uint8, scope: bytes32) -> uint64:
    """
    @notice Returns the block a triple was first anchored at.
    @param anchor The hash.
    @param kind The kind.
    @param scope The scope.
    @return The block number, or 0 if the triple was never anchored.
    """
    return self.anchors[anchor][kind][scope]
