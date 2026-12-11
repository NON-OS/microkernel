// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice NoxReleaseRegistry (nox/package/contracts/spec/RELEASE-REGISTRY.md):
/// release digests anchored on chain, bonded machines attesting that they
/// rebuilt a release to a digest, and a jury that slashes every attester
/// of a digest that does not reproduce.
interface INoxReleaseRegistry {
    enum ClaimState {
        None,
        Open,
        Challenged,
        Refuted,
        Upheld
    }

    struct Anchor {
        address publisher;
        bytes32 sourceHash;
        bytes32 recipeDigest;
        bytes32 digest;
        uint64 publishedAt;
    }

    struct Claim {
        bytes32 anchorId;
        bytes32 digest;
        ClaimState state;
        address challenger;
        uint256 fee;
        uint256 stake;
        bytes32 juryId;
        bytes32[] attesters;
    }

    struct Attestation {
        bytes32 digest;
        uint64 until;
        uint256 lock;
        bool released;
    }

    event Anchored(
        bytes32 indexed anchorId,
        address indexed publisher,
        bytes32 sourceHash,
        bytes32 recipeDigest,
        bytes32 digest
    );
    event Attested(
        bytes32 indexed anchorId, bytes32 indexed machineId, bytes32 digest, uint64 until
    );
    event LockReleased(bytes32 indexed anchorId, bytes32 indexed machineId);
    event Challenged(bytes32 indexed claimId, address indexed challenger, bytes32 juryId);
    event Upheld(bytes32 indexed claimId);
    event Refuted(bytes32 indexed claimId);
    event ChallengeFailed(bytes32 indexed claimId);
    event AttesterSlashed(bytes32 indexed claimId, bytes32 indexed machineId, uint256 amount);
    event AttesterGone(bytes32 indexed claimId, bytes32 indexed machineId);
    event Credited(address indexed account, uint256 amount);
    event CreditWithdrawn(address indexed account, address indexed to, uint256 amount);
    event FeesSet(uint256 juryFee, uint256 stake);

    error UnknownAnchor(bytes32 anchorId);
    error AlreadyAnchored(bytes32 anchorId);
    error ZeroDigest();
    error NotOperator();
    error AlreadyAttested(bytes32 machineId);
    error NotAttested(bytes32 machineId);
    error AlreadyReleased(bytes32 machineId);
    error TooManyAttesters();
    error TooManyChallenges();
    error WrongClaimState(ClaimState state);
    error NoAttesters();
    error StillLocked(uint64 until);
    error NotJury();
    error UnknownJury(bytes32 juryId);
    error NothingToWithdraw();

    function publish(bytes32 sourceHash, bytes32 recipeDigest, bytes32 digest)
        external
        returns (bytes32 anchorId);
    function attest(bytes32 anchorId, bytes32 machineId, bytes32 digest) external;
    function releaseLock(bytes32 anchorId, bytes32 machineId) external;
    function challenge(bytes32 anchorId, bytes32 digest) external returns (bytes32 juryId);
    function withdrawCredit(address to) external;
    function setFees(uint256 juryFee, uint256 stake) external;

    function anchorOf(bytes32 anchorId) external view returns (Anchor memory);
    function claimOf(bytes32 claimId) external view returns (Claim memory);
    function attestationOf(bytes32 anchorId, bytes32 machineId)
        external
        view
        returns (Attestation memory);
    function reproduced(bytes32 anchorId, bytes32 digest) external view returns (bool);
    function credit(address account) external view returns (uint256);
    function totalCredit() external view returns (uint256);
    function held() external view returns (uint256);
}
