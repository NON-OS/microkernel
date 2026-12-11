// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {EIP712} from "@openzeppelin/contracts/utils/cryptography/EIP712.sol";
import {Guarded} from "./common/Guarded.sol";
import {INoxJury} from "./interfaces/INoxJury.sol";
import {INoxMachineBond} from "./interfaces/INoxMachineBond.sol";
import {SettlePools} from "./settlement/SettlePools.sol";
import {SettleState} from "./settlement/SettleState.sol";
import {SettleAdmin} from "./settlement/SettleAdmin.sol";

/// @title NoxWorkSettlement
/// @notice One escrow for what NØNOS machines sell each other: paid and
/// escrowed installs, pay-per-use channels, bounties judged by a jury of
/// bonded machines, and the fee pools. Payouts are pull-only; the fee is
/// at most 10% and changes only through the timelock. No owner, no proxy.
contract NoxWorkSettlement is SettlePools, SettleAdmin {
    constructor(
        IERC20 nox_,
        INoxMachineBond bond_,
        INoxJury jury_,
        address treasury_,
        address timelock_,
        address guardian_,
        uint16 feeBps_,
        uint256 juryFee_,
        uint256 cap_
    )
        SettleState(nox_, bond_, jury_, treasury_)
        Guarded(timelock_, guardian_)
        EIP712("NONOS Settlement", "1")
    {
        _setFee(feeBps_);
        juryFee = juryFee_;
        cap = cap_;
    }
}
