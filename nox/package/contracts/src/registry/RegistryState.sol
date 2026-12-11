// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {EvenSplit} from "../lib/EvenSplit.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {ReentrancyGuard} from "@openzeppelin/contracts/utils/ReentrancyGuard.sol";
import {Guarded} from "../common/Guarded.sol";
import {INoxJury} from "../interfaces/INoxJury.sol";
import {INoxMachineBond} from "../interfaces/INoxMachineBond.sol";
import {INoxReleaseRegistry} from "../interfaces/INoxReleaseRegistry.sol";

/// @notice Storage, immutables and credit of NoxReleaseRegistry. Every NOX
/// it holds is a challenger's fee and stake (held) or a credit (pull only).
abstract contract RegistryState is INoxReleaseRegistry, Guarded, ReentrancyGuard {
    /// The jury subject kind of a release claim; the settlement uses 1 to 3.
    uint8 public constant SUBJECT_RELEASE = 4;
    /// Bit 0 of a verdict: the digest reproduces from the anchored source.
    uint256 internal constant REPRODUCES = 1;
    /// How long an attestation's lock stays before it can be released.
    uint64 public constant WINDOW = 7 days;
    /// The jury excludes every attester of a challenged digest, and it
    /// excludes at most nine machines.
    uint256 public constant MAX_ATTESTERS = 9;
    /// Attesters a digest needs, unchallenged, before it counts.
    uint256 public constant QUORUM = 3;

    IERC20 public immutable nox;
    INoxMachineBond public immutable bond;
    INoxJury public immutable jury;
    address public immutable treasury;

    uint256 public juryFee;
    uint256 public stake;
    uint256 public totalCredit;
    uint256 public held;

    mapping(bytes32 => Anchor) internal anchors;
    mapping(bytes32 => Claim) internal claims;
    mapping(bytes32 => mapping(bytes32 => Attestation)) internal attestations;
    mapping(bytes32 => uint64) public windowEnd;
    mapping(bytes32 => bytes32) public claimOfJury;
    /// Challenges opened on each claim (review R2): challenge n opens its
    /// jury on keccak256(abi.encode(claimId, n)), so a claim whose jury
    /// failed can be challenged again; the claim state keeps one open.
    mapping(bytes32 => uint256) public challenges;
    mapping(address => uint256) public credit;

    constructor(IERC20 nox_, INoxMachineBond bond_, INoxJury jury_, address treasury_) {
        if (address(nox_) == address(0) || treasury_ == address(0)) revert ZeroAddress();
        if (!bond_.isClient(address(this)) || !jury_.isClient(address(this))) {
            revert NotJury();
        }
        nox = nox_;
        bond = bond_;
        jury = jury_;
        treasury = treasury_;
    }

    function setFees(uint256 juryFee_, uint256 stake_) external onlyTimelock {
        juryFee = juryFee_;
        stake = stake_;
        emit FeesSet(juryFee_, stake_);
    }

    function anchorOf(bytes32 anchorId) external view returns (Anchor memory) {
        return anchors[anchorId];
    }

    function claimOf(bytes32 claimId) external view returns (Claim memory) {
        return claims[claimId];
    }

    function attestationOf(bytes32 anchorId, bytes32 machineId)
        external
        view
        returns (Attestation memory)
    {
        return attestations[anchorId][machineId];
    }

    function _credit(address to, uint256 amount) internal {
        if (amount == 0) return;
        credit[to] += amount;
        totalCredit += amount;
        emit Credited(to, amount);
    }

    /// @dev `amount` of held NOX split evenly among `to`, the remainder of
    /// the division to the treasury; all of it to the treasury when `to`
    /// is empty.
    function _split(uint256 amount, address[] memory to) internal {
        held -= amount;
        (uint256 share, uint256 rest) = EvenSplit.split(amount, to.length);
        for (uint256 i; i < to.length; ++i) {
            _credit(to[i], share);
        }
        _credit(treasury, rest);
    }
}
