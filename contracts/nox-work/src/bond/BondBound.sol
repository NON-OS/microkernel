// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {BondQuote} from "./BondQuote.sol";

/// @notice Registration and re-attestation from the quote a NØNOS kernel
/// actually signs (mk_attest_doc): its qualifyingData folds the nonce with
/// the capsule registry root and the DMA posture, so the quote also binds
/// what was running and whether the IOMMU confined it. The posture is
/// recorded in an event for buyers and juries to read; it is not judged.
abstract contract BondBound is BondQuote {
    function registerBound(
        Registration calldata r,
        Posture calldata p,
        bytes calldata quoteInfo,
        bytes32 sigR,
        bytes32 sigS,
        bytes32[] calldata enrolProof,
        uint256 amount
    ) external nonReentrant whenNotPaused returns (bytes32 machineId) {
        machineId = _admit(r, enrolProof, amount);
        bytes32 extra = _bound(_nonce(machineId, r.operator, r.refBlock), p);
        _checkQuote(r.akX, r.akY, r.release, extra, quoteInfo, sigR, sigS);
        _enrol(machineId, r, amount);
        _posture(machineId, 0, p);
    }

    function reattestBound(
        bytes32 machineId,
        bytes32 release,
        uint64 refBlock,
        Posture calldata p,
        bytes calldata quoteInfo,
        bytes32 sigR,
        bytes32 sigS
    ) external whenNotPaused {
        Machine storage m = _reattestable(machineId);
        bytes32 extra = _bound(_nonce(machineId, m.operator, refBlock), p);
        _checkQuote(m.akX, m.akY, release, extra, quoteInfo, sigR, sigS);
        _posture(machineId, _append(machineId, m, release), p);
    }

    function _posture(bytes32 machineId, uint32 attestation, Posture calldata p) private {
        emit PostureAttested(
            machineId,
            attestation,
            p.registryRoot,
            p.dmaVendor,
            p.dmaEnforcing,
            p.unconfinedGrants,
            p.identityDevices
        );
    }
}
