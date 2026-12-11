// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {ReentrancyGuard} from "@openzeppelin/contracts/utils/ReentrancyGuard.sol";
import {Guarded} from "../common/Guarded.sol";
import {INoxMachineBond} from "../interfaces/INoxMachineBond.sol";
import {INoxJury} from "../interfaces/INoxJury.sol";
import {IWorkEvents} from "../interfaces/IWorkEvents.sol";
import {IWorkTypes} from "../interfaces/IWorkTypes.sol";
import {FeeSplit} from "../lib/FeeSplit.sol";

/// @notice Storage, immutables and the money helpers of NoxWorkSettlement.
/// Every NOX the settlement holds is in exactly one of three places: credit
/// (owed and withdrawable), held (escrow, channels, bounties, disputes) or
/// pooled (unclaimed epoch pools).
abstract contract SettleState is IWorkTypes, IWorkEvents, Guarded, ReentrancyGuard {
    uint64 public constant GRACE = 1 days;
    uint64 public constant EPOCH = 7 days;
    uint64 public constant DELIVERY_WINDOW = 3 days;
    uint8 internal constant MAX_CLAIMS = 8;
    uint8 internal constant SUBJECT_BOUNTY = 1;
    uint8 internal constant SUBJECT_ORDER = 2;
    uint8 internal constant SUBJECT_SCORE = 3;
    uint8 internal constant FREE = 0;
    uint8 internal constant PAID = 1;
    uint8 internal constant PER_USE = 2;
    uint8 internal constant ESCROWED = 3;
    uint8 internal constant POOL_WORK = 1;
    uint8 internal constant POOL_CREATOR = 2;

    IERC20 public immutable nox;
    INoxMachineBond public immutable bond;
    INoxJury public immutable jury;
    address public immutable treasury;
    uint64 public immutable genesis;

    uint16 public feeBps;
    uint256 public juryFee;
    uint256 public cap;
    uint256 public held;
    uint256 public pooled;
    uint256 public totalCredit;

    mapping(address => uint256) public credit;
    mapping(bytes32 => Entry) internal listings;
    mapping(bytes32 => Order) internal orders;
    mapping(bytes32 => Channel) internal channels;
    mapping(bytes32 => Bounty) internal bounties;
    mapping(bytes32 => Dispute) internal disputes;
    /// Score challenges opened on each listing, and whether one is open
    /// (review S1): challenge n opens its jury on the subject
    /// keccak256(abi.encode(listingId, n)), so a listing whose score jury
    /// failed can be challenged again, one jury at a time.
    mapping(bytes32 => uint256) public scoreChallenges;
    mapping(bytes32 => bool) internal scoreOpen;
    mapping(address => uint256) internal orderNonce;
    mapping(address => uint64) public openNonce;
    mapping(address => uint256) internal postNonce;
    mapping(uint64 => mapping(uint8 => uint256)) public poolPot;
    mapping(uint64 => mapping(uint8 => uint256)) public poolWeight;
    mapping(uint64 => mapping(uint8 => mapping(address => uint256))) public weightOf;

    constructor(IERC20 nox_, INoxMachineBond bond_, INoxJury jury_, address treasury_) {
        if (address(nox_) == address(0) || treasury_ == address(0)) revert ZeroAddress();
        if (bond_.settlement() != address(this) || bond_.jury() != address(jury_)) {
            revert NotPaired();
        }
        nox = nox_;
        bond = bond_;
        jury = jury_;
        treasury = treasury_;
        genesis = uint64(block.timestamp);
    }

    function epochNow() public view returns (uint64) {
        return (uint64(block.timestamp) - genesis) / EPOCH;
    }

    function _credit(address to, uint256 amount) internal {
        credit[to] += amount;
        totalCredit += amount;
    }

    function _hold(uint256 amount) internal {
        uint256 next = held + amount;
        if (next > cap) revert OverCap(next, cap);
        held = next;
    }

    /// @dev Pays a settled amount out of held funds: the fee is split into
    /// the treasury's credit and this epoch's pools, the rest is credited.
    function _settle(bytes32 subject, uint256 amount, address payee, address creator) internal {
        held -= amount;
        FeeSplit.Parts memory p = FeeSplit.split(amount, feeBps);
        _credit(payee, amount - p.fee);
        if (p.fee == 0) return;
        uint64 e = epochNow();
        _credit(treasury, p.treasury);
        poolPot[e][POOL_CREATOR] += p.creators;
        poolPot[e][POOL_WORK] += p.work;
        pooled += p.creators + p.work;
        if (creator != address(0)) {
            weightOf[e][POOL_CREATOR][creator] += p.fee;
            poolWeight[e][POOL_CREATOR] += p.fee;
        }
        emit FeeTaken(subject, p.fee, e);
    }

    /// @dev A jury fee goes to the jurors who voted with the outcome, each
    /// also earning one work-pool unit; with none, to the treasury.
    function _payJurors(uint256 fee, address[] calldata winners) internal {
        held -= fee;
        uint256 n = winners.length;
        if (n == 0) return _credit(treasury, fee);
        uint256 share = fee / n;
        uint64 e = epochNow();
        for (uint256 i; i < n; ++i) {
            _credit(winners[i], share);
            weightOf[e][POOL_WORK][winners[i]] += 1;
        }
        poolWeight[e][POOL_WORK] += n;
        if (fee > share * n) _credit(treasury, fee - share * n);
    }

    function _refund(address to, uint256 amount) internal {
        held -= amount;
        _credit(to, amount);
    }
}
