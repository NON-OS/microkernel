// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {SettleState} from "./SettleState.sol";
import {FeeSplit} from "../lib/FeeSplit.sol";

/// @notice The timelock's parameters: the fee (never above 10%), the jury
/// fee and the cap on held funds. None of them moves a balance.
abstract contract SettleAdmin is SettleState {
    function setFeeBps(uint16 feeBps_) external onlyTimelock {
        _setFee(feeBps_);
    }

    function setJuryFee(uint256 juryFee_) external onlyTimelock {
        juryFee = juryFee_;
        emit JuryFeeSet(juryFee_);
    }

    function setCap(uint256 cap_) external onlyTimelock {
        cap = cap_;
        emit CapSet(cap_);
    }

    function _setFee(uint16 feeBps_) internal {
        if (feeBps_ > FeeSplit.MAX_FEE_BPS) revert FeeTooHigh(feeBps_);
        feeBps = feeBps_;
        emit FeeBpsSet(feeBps_);
    }
}
