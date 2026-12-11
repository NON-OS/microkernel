// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {SettleChannels} from "./SettleChannels.sol";
import {NoxFlow} from "../lib/NoxFlow.sol";

/// @notice Pull payouts: credit to any destination, and each ended epoch's
/// pools shared in proportion to weight (creators by fees their listings
/// paid, machine owners by jury seats on the winning side).
abstract contract SettlePools is SettleChannels {
    mapping(uint64 => mapping(uint8 => mapping(address => bool))) public poolClaimed;

    function withdrawCredit(address to) external nonReentrant {
        if (to == address(0)) revert ZeroAddress();
        uint256 amount = credit[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        credit[msg.sender] = 0;
        totalCredit -= amount;
        NoxFlow.send(nox, to, amount);
        emit CreditWithdrawn(msg.sender, to, amount);
    }

    function claimPool(uint8 pool, uint64 epoch, address to) external nonReentrant {
        if (pool != POOL_WORK && pool != POOL_CREATOR) revert UnknownPool(pool);
        if (epoch >= epochNow()) revert EpochNotOver(epoch);
        if (to == address(0)) revert ZeroAddress();
        if (poolClaimed[epoch][pool][msg.sender]) revert NothingToClaim();
        uint256 amount = poolShare(pool, epoch, msg.sender);
        if (amount == 0) revert NothingToClaim();
        poolClaimed[epoch][pool][msg.sender] = true;
        pooled -= amount;
        NoxFlow.send(nox, to, amount);
        emit PoolClaimed(pool, epoch, msg.sender, amount);
    }

    function poolShare(uint8 pool, uint64 epoch, address account) public view returns (uint256) {
        uint256 total = poolWeight[epoch][pool];
        if (total == 0) return 0;
        return poolPot[epoch][pool] * weightOf[epoch][pool][account] / total;
    }
}
