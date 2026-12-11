// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {EIP712} from "@openzeppelin/contracts/utils/cryptography/EIP712.sol";
import {Guarded} from "./common/Guarded.sol";
import {BondAdmin} from "./bond/BondAdmin.sol";
import {BondBound} from "./bond/BondBound.sol";
import {BondExit} from "./bond/BondExit.sol";
import {BondForfeit} from "./bond/BondForfeit.sol";
import {BondLocks} from "./bond/BondLocks.sol";
import {BondRegister} from "./bond/BondRegister.sol";
import {BondSlash} from "./bond/BondSlash.sol";
import {BondState} from "./bond/BondState.sol";

/// @title NoxMachineBond
/// @notice A machine's licence to publish, sell, take bounties and sit on
/// juries: NOX locked behind everything it signs, registered once per TPM
/// with a quote of a published NØNOS release, slashed whole for provable
/// lying, released 21 days after exit. No owner, no proxy, no emission.
contract NoxMachineBond is
    BondAdmin,
    BondRegister,
    BondBound,
    BondExit,
    BondForfeit,
    BondLocks,
    BondSlash
{
    constructor(
        IERC20 nox_,
        address treasury_,
        address settlement_,
        address jury_,
        address[] memory clients_,
        address timelock_,
        address guardian_,
        uint256 minBond_,
        uint256 cap_
    )
        BondState(nox_, treasury_, settlement_, jury_, clients_)
        Guarded(timelock_, guardian_)
        EIP712("NONOS Bond", "1")
    {
        if (minBond_ == 0) revert BondTooSmall(0, 1);
        minBond = minBond_;
        cap = cap_;
    }
}
