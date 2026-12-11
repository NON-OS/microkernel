// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {BondQuote} from "./BondQuote.sol";

/// @notice Registration and re-attestation from a quote whose extraData is
/// the nonce itself, as a TPM tool quoting the nonce directly produces.
abstract contract BondRegister is BondQuote {
    function register(
        Registration calldata r,
        bytes calldata quoteInfo,
        bytes32 sigR,
        bytes32 sigS,
        bytes32[] calldata enrolProof,
        uint256 amount
    ) external nonReentrant whenNotPaused returns (bytes32 machineId) {
        machineId = _admit(r, enrolProof, amount);
        bytes32 nonce = _nonce(machineId, r.operator, r.refBlock);
        _checkQuote(r.akX, r.akY, r.release, nonce, quoteInfo, sigR, sigS);
        _enrol(machineId, r, amount);
    }

    function reattest(
        bytes32 machineId,
        bytes32 release,
        uint64 refBlock,
        bytes calldata quoteInfo,
        bytes32 sigR,
        bytes32 sigS
    ) external whenNotPaused {
        Machine storage m = _reattestable(machineId);
        bytes32 nonce = _nonce(machineId, m.operator, refBlock);
        _checkQuote(m.akX, m.akY, release, nonce, quoteInfo, sigR, sigS);
        _append(machineId, m, release);
    }
}
