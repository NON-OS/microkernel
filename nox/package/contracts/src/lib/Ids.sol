// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

import {Tags} from "./Tags.sol";

/// @notice Every identifier derivation of abi/NOX_WORK_V1.md section 3, so
/// the contracts and the tests derive each one in exactly one place.
library Ids {
    function machine(bytes32 ekHash) internal pure returns (bytes32) {
        return keccak256(abi.encode(Tags.MACHINE, ekHash));
    }

    function enrolLeaf(bytes32 ekHash, bytes32 akX, bytes32 akY) internal pure returns (bytes32) {
        return keccak256(bytes.concat(keccak256(abi.encode(Tags.ENROL, ekHash, akX, akY))));
    }

    function image(bytes32 pcrSelectHash, bytes32 pcrDigest) internal pure returns (bytes32) {
        return keccak256(abi.encode(Tags.IMAGE, pcrSelectHash, pcrDigest));
    }

    /// @dev SHA-256, because the value travels in the TPM quote's extraData.
    function quoteNonce(
        address bond,
        bytes32 machineId,
        address operator,
        uint64 refBlock,
        bytes32 refHash
    ) internal view returns (bytes32) {
        return sha256(
            abi.encode(Tags.QUOTE, block.chainid, bond, machineId, operator, refBlock, refHash)
        );
    }

    function listing(address settlement, bytes32 machineId, bytes32 contentHash, bytes32 salt)
        internal
        view
        returns (bytes32)
    {
        return keccak256(
            abi.encode(Tags.LISTING, block.chainid, settlement, machineId, contentHash, salt)
        );
    }

    function order(address settlement, address buyer, bytes32 listingId, uint256 nonce)
        internal
        view
        returns (bytes32)
    {
        return keccak256(abi.encode(Tags.ORDER, block.chainid, settlement, buyer, listingId, nonce));
    }

    function channel(
        address settlement,
        address payer,
        address payee,
        bytes32 listingId,
        uint64 nonce
    ) internal view returns (bytes32) {
        return keccak256(
            abi.encode(Tags.CHANNEL, block.chainid, settlement, payer, payee, listingId, nonce)
        );
    }

    function bounty(address settlement, address poster, uint256 nonce)
        internal
        view
        returns (bytes32)
    {
        return keccak256(abi.encode(Tags.BOUNTY, block.chainid, settlement, poster, nonce));
    }

    function vault(bytes32 bountyId, bytes32 vaultHash, bytes32 vaultKey)
        internal
        pure
        returns (bytes32)
    {
        return keccak256(abi.encode(Tags.VAULT, bountyId, vaultHash, vaultKey));
    }

    function jury(address juryAddr, uint8 subjectKind, bytes32 subjectId, uint8 round)
        internal
        view
        returns (bytes32)
    {
        return keccak256(
            abi.encode(Tags.JURY, block.chainid, juryAddr, subjectKind, subjectId, round)
        );
    }

    function voteCommit(bytes32 juryId, bytes32 machineId, uint256 vote, bytes32 salt)
        internal
        pure
        returns (bytes32)
    {
        return keccak256(abi.encode(juryId, machineId, vote, salt));
    }

    /// @dev An anchored release: who published which source tree, built by
    /// which recipe, on this chain and registry.
    function anchor(address registry, address publisher, bytes32 sourceHash, bytes32 recipe)
        internal
        view
        returns (bytes32)
    {
        return
            keccak256(
                abi.encode(Tags.ANCHOR, block.chainid, registry, publisher, sourceHash, recipe)
            );
    }

    /// @dev One digest claimed for one anchored release.
    function claim(bytes32 anchorId, bytes32 digest) internal pure returns (bytes32) {
        return keccak256(abi.encode(anchorId, digest));
    }

    function proofBounty(address bounties, address poster, uint256 nonce)
        internal
        view
        returns (bytes32)
    {
        return keccak256(abi.encode(Tags.PROOF_BOUNTY, block.chainid, bounties, poster, nonce));
    }

    /// @dev What a claimant commits before the deadline, so a proof seen
    /// later cannot be claimed by someone else.
    function proofCommit(bytes32 bountyId, bytes32 machineId, bytes32 proofHash, bytes32 salt)
        internal
        pure
        returns (bytes32)
    {
        return keccak256(abi.encode(Tags.PROOF_COMMIT, bountyId, machineId, proofHash, salt));
    }
}
