// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {MerkleProof} from "@openzeppelin/contracts/utils/cryptography/MerkleProof.sol";
import {BondState} from "./BondState.sol";
import {Blake3} from "../lib/Blake3.sol";
import {Ids} from "../lib/Ids.sol";
import {NoxFlow} from "../lib/NoxFlow.sol";
import {P256} from "../lib/P256.sol";
import {QuoteParser} from "../lib/QuoteParser.sol";

/// @notice What every registration and re-attestation shares: the fresh
/// nonce, the check of the quote against the extraData expected, and the
/// writing of a new machine or attestation (TPM-QUOTE.md).
abstract contract BondQuote is BondState {
    /// binding.rs's domain separator, before challenge, root and posture.
    bytes internal constant BIND_CONTEXT = "nonos.attest.bind.v3";

    function _nonce(bytes32 machineId, address operator, uint64 refBlock)
        internal
        view
        returns (bytes32)
    {
        bytes32 refHash = refBlock < block.number ? blockhash(refBlock) : bytes32(0);
        if (refHash == bytes32(0)) revert StaleRefBlock(refBlock);
        return Ids.quoteNonce(address(this), machineId, operator, refBlock, refHash);
    }

    /// The qualifyingData a NØNOS kernel hands its TPM for challenge `nonce`:
    /// BLAKE3 over the context, the challenge, the capsule registry root and
    /// the DMA posture, exactly as src/security/attest_doc/binding.rs folds it.
    function _bound(bytes32 nonce, Posture calldata p) internal pure returns (bytes32) {
        bytes memory b = abi.encodePacked(
            BIND_CONTEXT,
            nonce,
            p.registryRoot,
            p.dmaVendor,
            p.dmaEnforcing,
            p.unconfinedGrants,
            p.identityDevices
        );
        return Blake3.hash(b);
    }

    function _checkQuote(
        bytes32 akX,
        bytes32 akY,
        bytes32 release,
        bytes32 extraData,
        bytes calldata quoteInfo,
        bytes32 sigR,
        bytes32 sigS
    ) internal view {
        if (!_live(release)) revert ReleaseNotLive(release);
        QuoteParser.Quote memory q = QuoteParser.parse(quoteInfo);
        if (q.extraData != extraData || Ids.image(q.pcrSelectHash, q.pcrDigest) != release) {
            revert QuoteMismatch();
        }
        if (!P256.verify(sha256(quoteInfo), sigR, sigS, akX, akY)) revert BadQuoteSignature();
    }

    /// Every check that comes before the quote: a new TPM, an enrolled key,
    /// enough bond under the cap.
    function _admit(Registration calldata r, bytes32[] calldata enrolProof, uint256 amount)
        internal
        view
        returns (bytes32 machineId)
    {
        if (r.operator == address(0) || r.owner == address(0)) revert ZeroAddress();
        machineId = Ids.machine(r.ekHash);
        if (machines[machineId].status != Status.None) revert AlreadyRegistered(machineId);
        bytes32 leaf = Ids.enrolLeaf(r.ekHash, r.akX, r.akY);
        if (!enrolRoots[MerkleProof.processProofCalldata(enrolProof, leaf)]) revert NotEnrolled();
        if (amount < minBond) revert BondTooSmall(amount, minBond);
        _withinCap(amount);
    }

    function _enrol(bytes32 machineId, Registration calldata r, uint256 amount) internal {
        uint32 slot = ++slots;
        _touch(machineId);
        Machine storage m = machines[machineId];
        (m.operator, m.owner, m.slot, m.attestations) = (r.operator, r.owner, slot, 1);
        (m.status, m.akX, m.akY, m.release, m.bond) =
        (Status.Active, r.akX, r.akY, r.release, amount);
        machineAtSlot[slot] = machineId;
        attestedRelease[machineId][0] = r.release;
        totalBonded += amount;
        _weighIn(machineId, amount);
        _rebase(m);
        NoxFlow.pull(nox, msg.sender, amount);
        emit Registered(machineId, r.operator, r.owner, r.release, amount);
    }

    /// The operator's machine, active, for a new attestation.
    function _reattestable(bytes32 machineId) internal view returns (Machine storage m) {
        m = _machine(machineId);
        if (msg.sender != m.operator) revert NotOperator();
        if (m.status != Status.Active) revert NotActive(machineId);
    }

    function _append(bytes32 machineId, Machine storage m, bytes32 release)
        internal
        returns (uint32 n)
    {
        n = m.attestations++;
        attestedRelease[machineId][n] = release;
        m.release = release;
        _sync(machineId);
        emit Reattested(machineId, n, release);
    }
}
