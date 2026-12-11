// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice The events and errors of NoxWorkSettlement (abi/NOX_WORK_V1.md
/// section 7).
interface IWorkEvents {
    event ChannelOpened(
        bytes32 indexed channelId,
        address indexed payer,
        address indexed payee,
        bytes32 listingId,
        uint256 amount,
        uint64 expiry,
        uint64 openNonce,
        address reclaimTo
    );
    event ChannelToppedUp(bytes32 indexed channelId, uint256 deposited);
    event ChannelSettled(bytes32 indexed channelId, uint256 cumulative, uint256 paid);
    event ChannelClosed(bytes32 indexed channelId, uint256 refunded);
    event Listed(
        bytes32 indexed listingId,
        bytes32 indexed machineId,
        uint8 kind,
        uint8 priceModel,
        uint256 price,
        address payout
    );
    event Delisted(bytes32 indexed listingId);
    event Purchased(
        bytes32 indexed orderId,
        bytes32 indexed listingId,
        address indexed buyer,
        uint256 price,
        bool escrowed
    );
    event OrderClosed(bytes32 indexed orderId, uint8 outcome);
    event BountyPosted(
        bytes32 indexed bountyId,
        address indexed poster,
        uint256 reward,
        uint64 claimEnd,
        uint64 revealEnd
    );
    event BountyClaimed(
        bytes32 indexed bountyId, bytes32 indexed machineId, uint8 index, bytes32 solution
    );
    event VaultOpened(bytes32 indexed bountyId, bytes32 vaultHash, bytes32 vaultKey);
    event BountyClosed(bytes32 indexed bountyId, uint8 outcome, bytes32 winner);
    event ScoreChallenged(bytes32 indexed listingId, address indexed challenger, bytes32 juryId);
    event FeeTaken(bytes32 indexed subject, uint256 fee, uint64 epoch);
    event PoolClaimed(
        uint8 indexed pool, uint64 indexed epoch, address indexed account, uint256 amount
    );
    event CreditWithdrawn(address indexed account, address indexed to, uint256 amount);
    event FeeBpsSet(uint16 feeBps);
    event JuryFeeSet(uint256 juryFee);
    event CapSet(uint256 cap);

    error NotPaired();
    error UnknownListing(bytes32 listingId);
    error ListingExists(bytes32 listingId);
    error BadStatement();
    error WrongPriceModel(uint8 priceModel);
    error BadListing();
    error PriceAbove(uint256 price, uint256 maxPrice);
    error StakeTooSmall(uint256 stake, uint256 minimum);
    error MachineInactive(bytes32 machineId);
    error NotOperator();
    error WrongState();
    error ChallengeOpen();
    error TooManyChallenges();
    error NotBuyer();
    error TooEarly();
    error TooLate();
    error UnknownChannel(bytes32 channelId);
    error BadExpiry(uint64 expiry);
    error BadVoucher(uint256 index);
    error PayeeMismatch();
    error FeeTooHigh(uint16 feeBps);
    error OverCap(uint256 held, uint256 cap);
    error BadWindows();
    error TooManyClaims();
    error AlreadyClaimed();
    error NotPoster();
    error VaultMismatch();
    error NotJury();
    error EpochNotOver(uint64 epoch);
    error NothingToClaim();
    error NothingToWithdraw();
    error UnknownPool(uint8 pool);
}
