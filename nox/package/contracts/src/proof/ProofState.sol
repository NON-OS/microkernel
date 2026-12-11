// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {ReentrancyGuard} from "@openzeppelin/contracts/utils/ReentrancyGuard.sol";
import {Guarded} from "../common/Guarded.sol";
import {INoxJury} from "../interfaces/INoxJury.sol";
import {INoxMachineBond} from "../interfaces/INoxMachineBond.sol";
import {INoxProofBounty} from "../interfaces/INoxProofBounty.sol";

/// @notice Storage, immutables and credit of NoxProofBounty. Every NOX it
/// holds is an open bounty's reward and jury fee (held) or a credit.
abstract contract ProofState is INoxProofBounty, Guarded, ReentrancyGuard {
    /// The jury subject kind of a proof bounty; 1 to 4 are taken.
    uint8 public constant SUBJECT_PROOF = 5;
    /// One vote bit per claim, and the jury counts eight bits.
    uint8 public constant MAX_CLAIMS = 8;
    /// The shortest reveal window, so every claimant can reveal.
    uint64 public constant MIN_REVEAL = 1 days;
    /// In a sealed-tests bounty, vote bit 7 says the sealed key did not
    /// open the tests, so such a bounty takes at most 7 claims.
    uint8 public constant SEAL_FAILED_BIT = 7;
    /// A wrapped vault key: the X25519 ephemeral key 32, the ChaCha20-Poly1305
    /// ciphertext 32 and tag 16 (userland/nonos_nox_chunks/src/vault_wrap.rs).
    uint256 public constant WRAP_LEN = 80;

    uint8 internal constant UNMET_NO_PROOF = 1;
    uint8 internal constant UNMET_NONE_PASSED = 2;
    uint8 internal constant UNMET_JURY_FAILED = 3;

    IERC20 public immutable nox;
    INoxMachineBond public immutable bond;
    INoxJury public immutable jury;
    address public immutable treasury;

    uint256 public juryFee;
    uint256 public totalCredit;
    uint256 public held;

    mapping(bytes32 => Bounty) internal bounties;
    mapping(address => uint256) public postNonce;
    mapping(bytes32 => bytes32) public bountyOfJury;
    mapping(address => uint256) public credit;
    /// Each machine's X25519 key for sealed tests, set by its operator.
    mapping(bytes32 => bytes32) public sealKey;
    /// keccak256 of the wrapped keys the poster sealed to each panel.
    mapping(bytes32 => bytes32) public sealOf;

    constructor(IERC20 nox_, INoxMachineBond bond_, INoxJury jury_, address treasury_) {
        if (address(nox_) == address(0) || treasury_ == address(0)) revert ZeroAddress();
        if (!bond_.isClient(address(this)) || !jury_.isClient(address(this))) revert NotJury();
        nox = nox_;
        bond = bond_;
        jury = jury_;
        treasury = treasury_;
    }

    function setJuryFee(uint256 juryFee_) external onlyTimelock {
        juryFee = juryFee_;
        emit JuryFeeSet(juryFee_);
    }

    function bountyOf(bytes32 bountyId) external view returns (Bounty memory) {
        return bounties[bountyId];
    }

    function _credit(address to, uint256 amount) internal {
        if (amount == 0) return;
        credit[to] += amount;
        totalCredit += amount;
        emit Credited(to, amount);
    }

    /// @dev Closes `b`: `amount` of its held NOX to `to`, every claim's lock
    /// released.
    function _close(Bounty storage b, address to, uint256 amount) internal {
        held -= amount;
        _credit(to, amount);
        for (uint256 i; i < b.claims; ++i) {
            bond.unlock(b.claimants[i], b.claimLock);
        }
        b.state = State.Closed;
    }
}
