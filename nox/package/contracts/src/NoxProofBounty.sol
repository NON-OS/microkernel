// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {Guarded} from "./common/Guarded.sol";
import {INoxJury} from "./interfaces/INoxJury.sol";
import {INoxMachineBond} from "./interfaces/INoxMachineBond.sol";
import {NoxFlow} from "./lib/NoxFlow.sol";
import {ProofClaims} from "./proof/ProofClaims.sol";
import {ProofJudging} from "./proof/ProofJudging.sol";
import {ProofSeal} from "./proof/ProofSeal.sol";
import {ProofState} from "./proof/ProofState.sol";

/// @title NoxProofBounty
/// @notice A reward behind a sealed Lean theorem statement, or behind
/// hidden tests sealed to the drawn jurors: bonded machines commit to work,
/// reveal it, and a jury re-checks each (`lake build` and check_axioms, or
/// the hidden tests). Proof of useful work: the reward pays only for work
/// that passes. Pull payouts only; the guardian pauses new bounties
/// and claims, never a reveal, a judgement or a withdrawal.
contract NoxProofBounty is ProofClaims, ProofJudging, ProofSeal {
    constructor(
        IERC20 nox_,
        INoxMachineBond bond_,
        INoxJury jury_,
        address treasury_,
        address timelock_,
        address guardian_,
        uint256 juryFee_
    ) ProofState(nox_, bond_, jury_, treasury_) Guarded(timelock_, guardian_) {
        juryFee = juryFee_;
        emit JuryFeeSet(juryFee_);
    }

    function withdrawCredit(address to) external nonReentrant {
        if (to == address(0)) revert ZeroAddress();
        uint256 amount = credit[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        credit[msg.sender] = 0;
        totalCredit -= amount;
        NoxFlow.send(nox, to, amount);
        emit CreditWithdrawn(msg.sender, to, amount);
    }
}
