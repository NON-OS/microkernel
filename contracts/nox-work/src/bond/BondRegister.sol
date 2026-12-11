// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {MerkleProof} from "@openzeppelin/contracts/utils/cryptography/MerkleProof.sol";
import {BondState} from "./BondState.sol";
import {Ids} from "../lib/Ids.sol";
import {NoxFlow} from "../lib/NoxFlow.sol";
import {P256} from "../lib/P256.sol";
import {QuoteParser} from "../lib/QuoteParser.sol";

/// @notice Registration and re-attestation: a TPM quote of a published
/// release, signed by an enrolled attestation key (TPM-QUOTE.md).
abstract contract BondRegister is BondState {
    function register(
        Registration calldata r,
        bytes calldata quoteInfo,
        bytes32 sigR,
        bytes32 sigS,
        bytes32[] calldata enrolProof,
        uint256 amount
    ) external nonReentrant whenNotPaused returns (bytes32 machineId) {
        if (r.operator == address(0) || r.owner == address(0)) revert ZeroAddress();
        machineId = Ids.machine(r.ekHash);
        if (machines[machineId].status != Status.None) revert AlreadyRegistered(machineId);
        bytes32 leaf = Ids.enrolLeaf(r.ekHash, r.akX, r.akY);
        if (!enrolRoots[MerkleProof.processProofCalldata(enrolProof, leaf)]) revert NotEnrolled();
        if (amount < minBond) revert BondTooSmall(amount, minBond);
        _withinCap(amount);
        _checkQuote(
            machineId, r.operator, r.akX, r.akY, r.release, r.refBlock, quoteInfo, sigR, sigS
        );

        uint32 slot = ++slots;
        Machine storage m = machines[machineId];
        m.operator = r.operator;
        m.owner = r.owner;
        m.slot = slot;
        m.attestations = 1;
        m.status = Status.Active;
        m.akX = r.akX;
        m.akY = r.akY;
        m.release = r.release;
        m.bond = amount;
        machineAtSlot[slot] = machineId;
        attestedRelease[machineId][0] = r.release;
        totalBonded += amount;
        _weighIn(m, amount);
        _rebase(m);
        NoxFlow.pull(nox, msg.sender, amount);
        emit Registered(machineId, r.operator, r.owner, r.release, amount);
    }

    function reattest(
        bytes32 machineId,
        bytes32 release,
        uint64 refBlock,
        bytes calldata quoteInfo,
        bytes32 sigR,
        bytes32 sigS
    ) external whenNotPaused {
        Machine storage m = _machine(machineId);
        if (msg.sender != m.operator) revert NotOperator();
        if (m.status != Status.Active) revert NotActive(machineId);
        _checkQuote(machineId, m.operator, m.akX, m.akY, release, refBlock, quoteInfo, sigR, sigS);
        uint32 n = m.attestations++;
        attestedRelease[machineId][n] = release;
        m.release = release;
        emit Reattested(machineId, n, release);
    }

    function _checkQuote(
        bytes32 machineId,
        address operator,
        bytes32 akX,
        bytes32 akY,
        bytes32 release,
        uint64 refBlock,
        bytes calldata quoteInfo,
        bytes32 sigR,
        bytes32 sigS
    ) private view {
        if (!_live(release)) revert ReleaseNotLive(release);
        bytes32 refHash = refBlock < block.number ? blockhash(refBlock) : bytes32(0);
        if (refHash == bytes32(0)) revert StaleRefBlock(refBlock);
        QuoteParser.Quote memory q = QuoteParser.parse(quoteInfo);
        bytes32 nonce = Ids.quoteNonce(address(this), machineId, operator, refBlock, refHash);
        if (q.extraData != nonce || Ids.image(q.pcrSelectHash, q.pcrDigest) != release) {
            revert QuoteMismatch();
        }
        if (!P256.verify(sha256(quoteInfo), sigR, sigS, akX, akY)) revert BadQuoteSignature();
    }
}
