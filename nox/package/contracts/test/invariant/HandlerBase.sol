// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {NoxWorkSettlement} from "../../src/NoxWorkSettlement.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {MockNox} from "../helpers/MockNox.sol";
import {StatementSigner} from "../helpers/StatementSigner.sol";

/// @notice The handler's actors and state, with the calls that need no
/// orders or channels: bounties that lapse, withdrawals and time.
abstract contract HandlerBase is Test, StatementSigner {
    NoxWorkSettlement internal work;
    IERC20 internal nox;
    bytes32[] internal paid;
    bytes32[] internal escrowed;
    address[] public actors;
    uint256[] internal keys;
    bytes32[] public channelIds;
    bytes32[] internal orderIds;
    bytes32[] internal bountyIds;
    mapping(bytes32 => uint256) internal payerOf;

    constructor(
        NoxWorkSettlement work_,
        IERC20 nox_,
        bytes32[] memory paid_,
        bytes32[] memory escrowed_
    ) {
        work = work_;
        nox = nox_;
        paid = paid_;
        escrowed = escrowed_;
        for (uint256 i; i < 4; ++i) {
            (address a, uint256 k) = makeAddrAndKey(string.concat("actor", vm.toString(i)));
            actors.push(a);
            keys.push(k);
            MockNox(address(nox)).mint(a, 1e30);
            vm.prank(a);
            nox.approve(address(work), type(uint256).max);
        }
    }

    function postAndLapse(uint256 who, uint96 reward) external {
        reward = uint96(bound(reward, 1, 1e24));
        vm.startPrank(actors[who % 4]);
        bytes32 id = work.post(
            Ids.vault(bytes32(0), 0, 0),
            reward,
            uint64(block.timestamp + 1),
            uint64(block.timestamp + 1 days + 1)
        );
        vm.stopPrank();
        bountyIds.push(id);
    }

    function lapse(uint256 which) external {
        if (bountyIds.length == 0) return;
        bytes32 id = bountyIds[which % bountyIds.length];
        if (uint8(work.bountyOf(id).state) != 1 || block.timestamp < work.bountyOf(id).revealEnd) {
            return;
        }
        work.lapseBounty(id);
    }

    function withdraw(uint256 who) external {
        address a = actors[who % 4];
        if (work.credit(a) == 0) return;
        vm.prank(a);
        work.withdrawCredit(a);
    }

    function warp(uint32 by) external {
        vm.warp(block.timestamp + bound(by, 1, 5 days));
    }
}
