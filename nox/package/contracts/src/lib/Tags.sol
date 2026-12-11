// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice The domain tags at the head of every id and commitment, each the
/// keccak256 of its ASCII label (abi/NOX_WORK_V1.md section 3).
library Tags {
    bytes32 internal constant CHANNEL = keccak256("NONOS.nox.channel.v1");
    bytes32 internal constant ORDER = keccak256("NONOS.nox.order.v1");
    bytes32 internal constant LISTING = keccak256("NONOS.nox.listing.v1");
    bytes32 internal constant MACHINE = keccak256("NONOS.nox.machine.v1");
    bytes32 internal constant ENROL = keccak256("NONOS.nox.enrol.v1");
    bytes32 internal constant QUOTE = keccak256("NONOS.nox.quote.v1");
    bytes32 internal constant IMAGE = keccak256("NONOS.nox.image.v1");
    bytes32 internal constant BOUNTY = keccak256("NONOS.nox.bounty.v1");
    bytes32 internal constant VAULT = keccak256("NONOS.nox.vault.v1");
    bytes32 internal constant JURY = keccak256("NONOS.nox.jury.v1");
    bytes32 internal constant ANCHOR = keccak256("NONOS.nox.anchor.v1");
    bytes32 internal constant PROOF_BOUNTY = keccak256("NONOS.nox.proof.bounty.v1");
    bytes32 internal constant PROOF_COMMIT = keccak256("NONOS.nox.proof.commit.v1");
}
