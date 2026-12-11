// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice The stored types of NoxWorkSettlement (abi/NOX_WORK_V1.md section 7).
interface IWorkTypes {
    enum OrderState {
        None,
        Held,
        Contested,
        Paid,
        Refunded
    }

    enum BountyState {
        None,
        Open,
        Judging,
        Closed
    }

    struct Listing {
        uint8 kind;
        uint8 priceModel;
        bytes32 unit;
        uint256 price;
        address payout;
        bytes32 contentHash;
        bytes32 claimHash;
        uint256 stake;
        bytes32 salt;
    }

    struct Entry {
        bytes32 machineId;
        Listing listing;
        bool active;
        bool stakeLocked;
        uint32 open;
    }

    struct Order {
        bytes32 listingId;
        address buyer;
        uint64 heldUntil;
        OrderState state;
        uint256 price;
    }

    struct Channel {
        address payer;
        address payee;
        address reclaimTo;
        uint64 expiry;
        uint64 openNonce;
        bool closed;
        bytes32 listingId;
        uint256 deposited;
        uint256 settled;
    }

    struct Bounty {
        address poster;
        uint64 claimEnd;
        uint64 revealEnd;
        BountyState state;
        uint8 claims;
        bytes32 vaultCommit;
        uint256 reward;
        uint256 juryFee;
        uint256 claimLock;
        bytes32[8] claimants;
    }

    struct Dispute {
        uint8 kind;
        bytes32 subjectId;
        address disputer;
        uint256 fee;
        uint256 deposit;
    }
}
