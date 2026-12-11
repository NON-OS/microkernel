// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice The Statement a bonded machine signs for everything it asserts
/// (abi/NOX_WORK_V1.md section 4), and the predicates that make lying about
/// one provable.
library Statements {
    uint8 internal constant LISTING = 1;
    uint8 internal constant RECEIPT = 2;
    uint8 internal constant SCORE = 3;
    uint8 internal constant CLAIM = 4;
    uint8 internal constant VOTE = 5;

    bytes32 internal constant TYPEHASH = keccak256(
        "Statement(bytes32 machineId,uint8 kind,bytes32 subject,uint64 seq,bytes32 body,bytes32 release,uint32 attestation)"
    );

    struct Statement {
        bytes32 machineId;
        uint8 kind;
        bytes32 subject;
        uint64 seq;
        bytes32 body;
        bytes32 release;
        uint32 attestation;
    }

    function structHash(Statement calldata s) internal pure returns (bytes32) {
        return keccak256(
            abi.encode(
                TYPEHASH, s.machineId, s.kind, s.subject, s.seq, s.body, s.release, s.attestation
            )
        );
    }

    /// @dev Two statements by one machine for one slot that say different
    /// things. Signatures are checked by the caller.
    function equivocate(Statement calldata a, Statement calldata b) internal pure returns (bool) {
        return a.machineId == b.machineId && a.kind == b.kind && a.subject == b.subject
            && a.seq == b.seq && a.body != b.body;
    }
}
