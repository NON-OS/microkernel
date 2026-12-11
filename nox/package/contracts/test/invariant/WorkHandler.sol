// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {NoxWorkSettlement} from "../../src/NoxWorkSettlement.sol";
import {Vouchers} from "../../src/lib/Vouchers.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {HandlerBase} from "./HandlerBase.sol";

/// @notice Drives the settlement with bounded random calls from a few
/// actors; every call either succeeds or is skipped, so the fuzzer explores
/// states rather than reverts.
contract WorkHandler is HandlerBase {
    constructor(
        NoxWorkSettlement work_,
        IERC20 nox_,
        bytes32[] memory paid_,
        bytes32[] memory escrowed_
    ) HandlerBase(work_, nox_, paid_, escrowed_) {}

    function buy(uint256 who, uint256 which) external {
        vm.prank(actors[who % 4]);
        work.buy(paid[which % paid.length], type(uint256).max);
    }

    function buyEscrowed(uint256 who, uint256 which) external {
        vm.prank(actors[who % 4]);
        orderIds.push(work.buyEscrowed(escrowed[which % escrowed.length], type(uint256).max));
    }

    function finishOrder(uint256 which, bool byBuyer) external {
        if (orderIds.length == 0) return;
        bytes32 id = orderIds[which % orderIds.length];
        NoxWorkSettlement.Order memory o = work.orderOf(id);
        if (uint8(o.state) != 1) return;
        if (byBuyer) {
            vm.prank(o.buyer);
            work.confirm(id);
        } else if (block.timestamp >= o.heldUntil) {
            work.collect(id);
        }
    }

    function openChannel(uint256 who, uint96 amount) external {
        amount = uint96(bound(amount, 1, 1e24));
        uint256 i = who % 4;
        vm.prank(actors[i]);
        bytes32 id = work.open(
            actors[(i + 1) % 4], "service", amount, uint64(block.timestamp + 10 days), actors[i]
        );
        channelIds.push(id);
        payerOf[id] = i;
    }

    function settleVoucher(uint256 which, uint256 cumulative) external {
        if (channelIds.length == 0) return;
        bytes32 id = channelIds[which % channelIds.length];
        if (work.closed(id) || block.timestamp >= work.expiryOf(id) + 1 days) return;
        cumulative = bound(cumulative, 1, work.deposited(id));
        address payer = actors[payerOf[id]];
        Vouchers.Voucher[] memory vs = new Vouchers.Voucher[](1);
        vs[0] = Vouchers.Voucher(
            id,
            payer,
            work.channelOf(id).payee,
            "service",
            "unit",
            cumulative,
            1,
            work.expiryOf(id),
            0
        );
        bytes32 hash = keccak256(abi.encode(Vouchers.TYPEHASH, vs[0]));
        bytes[] memory sigs = new bytes[](1);
        sigs[0] = signDigest(keys[payerOf[id]], typedDigest(address(work), hash));
        work.settle(vs, sigs);
    }

    function closeChannel(uint256 which) external {
        if (channelIds.length == 0) return;
        bytes32 id = channelIds[which % channelIds.length];
        if (work.closed(id) || block.timestamp < work.expiryOf(id) + 1 days) return;
        work.close(id);
    }
}
