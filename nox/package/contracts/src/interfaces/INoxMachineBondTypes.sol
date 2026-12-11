// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice The types, events and errors of NoxMachineBond (abi/NOX_WORK_V1.md
/// section 6).
interface INoxMachineBondTypes {
    enum Status {
        None,
        Active,
        Exiting,
        Closed,
        Slashed
    }

    enum SlashReason {
        None,
        Equivocation,
        Contradiction,
        LostJury
    }

    struct Registration {
        bytes32 ekHash;
        bytes32 akX;
        bytes32 akY;
        address operator;
        address owner;
        bytes32 release;
        uint64 refBlock;
    }

    /// What a NØNOS kernel folds beside the challenge into its quote's
    /// qualifyingData (src/security/attest_doc/binding.rs).
    struct Posture {
        bytes32 registryRoot;
        uint8 dmaVendor;
        bool dmaEnforcing;
        uint32 unconfinedGrants;
        uint32 identityDevices;
    }

    struct Machine {
        address operator;
        uint32 slot;
        uint32 attestations;
        Status status;
        uint64 exitAt;
        address owner;
        bytes32 akX;
        bytes32 akY;
        bytes32 release;
        uint256 bond;
        uint256 locked;
        uint256 rewardDebt;
    }

    struct Release {
        bool published;
        bool revoked;
    }

    event Registered(
        bytes32 indexed machineId,
        address indexed operator,
        address indexed owner,
        bytes32 release,
        uint256 amount
    );
    event Reattested(bytes32 indexed machineId, uint32 attestation, bytes32 release);
    event PostureAttested(
        bytes32 indexed machineId,
        uint32 attestation,
        bytes32 registryRoot,
        uint8 dmaVendor,
        bool dmaEnforcing,
        uint32 unconfinedGrants,
        uint32 identityDevices
    );
    event BondChanged(bytes32 indexed machineId, uint256 bond, uint256 locked);
    event Warming(bytes32 indexed machineId, uint256 warming, uint64 warmAt);
    event Warmed(bytes32 indexed machineId, uint256 amount);
    event Forfeited(bytes32 indexed machineId, uint256 amount);
    event ExitRequested(bytes32 indexed machineId, uint64 withdrawableAt);
    event BondWithdrawn(bytes32 indexed machineId, address indexed to, uint256 amount);
    event Slashed(
        bytes32 indexed machineId, uint8 indexed reason, address indexed prover, uint256 amount
    );
    event ReleasePublished(bytes32 indexed release, bytes32 sourceHash);
    event ReleaseRevoked(bytes32 indexed release);
    event EnrolRootSet(bytes32 indexed root, bool accepted);
    event MinBondSet(uint256 minBond);
    event CapSet(uint256 cap);
    event CreditWithdrawn(address indexed account, address indexed to, uint256 amount);

    error UnknownMachine(bytes32 machineId);
    error AlreadyRegistered(bytes32 machineId);
    error NotEnrolled();
    error ReleaseNotLive(bytes32 release);
    error StaleRefBlock(uint64 refBlock);
    error QuoteMismatch();
    error BadQuoteSignature();
    error BondTooSmall(uint256 amount, uint256 minBond);
    error OverCap(uint256 total, uint256 cap);
    error NotOperator();
    error NotOwner();
    error NotActive(bytes32 machineId);
    error StillLocked(uint256 locked);
    error ExitPending(uint64 withdrawableAt);
    error InsufficientFreeBond(uint256 free, uint256 amount);
    error NothingWarming(bytes32 machineId);
    error NotWarm(uint64 warmAt);
    error NotLocker();
    error BadSignature();
    error NotLying();
    error NothingToSlash(bytes32 machineId);
    error NothingToWithdraw();
    error AmountOutOfRange();
    error NotDrawable(bytes32 machineId);
    error StillOwed(bytes32 machineId);
}
