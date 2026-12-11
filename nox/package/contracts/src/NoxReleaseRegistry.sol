// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {Guarded} from "./common/Guarded.sol";
import {INoxJury} from "./interfaces/INoxJury.sol";
import {INoxMachineBond} from "./interfaces/INoxMachineBond.sol";
import {NoxFlow} from "./lib/NoxFlow.sol";
import {RegistryAnchors} from "./registry/RegistryAnchors.sol";
import {RegistryChallenges} from "./registry/RegistryChallenges.sol";
import {RegistryState} from "./registry/RegistryState.sol";

/// @title NoxReleaseRegistry
/// @notice Release digests anchored on chain, and bonded machines attesting
/// that they rebuilt a release reproducibly to a digest. An attester whose
/// digest a jury finds does not reproduce is slashed. Pull payouts only; the
/// guardian can pause new anchors, attestations and challenges, never a
/// withdrawal, a lock release or a verdict.
contract NoxReleaseRegistry is RegistryAnchors, RegistryChallenges {
    constructor(
        IERC20 nox_,
        INoxMachineBond bond_,
        INoxJury jury_,
        address treasury_,
        address timelock_,
        address guardian_,
        uint256 juryFee_,
        uint256 stake_
    ) RegistryState(nox_, bond_, jury_, treasury_) Guarded(timelock_, guardian_) {
        juryFee = juryFee_;
        stake = stake_;
        emit FeesSet(juryFee_, stake_);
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
