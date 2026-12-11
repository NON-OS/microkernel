// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {NoxMachineBond} from "../../src/NoxMachineBond.sol";
import {Guarded} from "../../src/common/Guarded.sol";
import {NoxFlow} from "../../src/lib/NoxFlow.sol";
import {BondFixture} from "../helpers/BondFixture.sol";
import {FeeNox} from "../helpers/MockNox.sol";

contract BondGuardTest is BondFixture {
    function test_theGuardianMovesNothing() public {
        Rig memory g = registered(MIN_BOND);
        uint256 before = nox.balanceOf(address(bond));
        vm.startPrank(guardian);
        bond.pause();
        bond.revokeRelease(release);
        vm.expectRevert(Guarded.NotTimelock.selector);
        bond.setCap(0);
        vm.expectRevert(Guarded.NotTimelock.selector);
        bond.setMinBond(1);
        vm.stopPrank();
        assertEq(nox.balanceOf(address(bond)), before);
        assertEq(bond.machineOf(g.machineId).bond, MIN_BOND);
        vm.prank(g.owner);
        bond.requestExit(g.machineId);
    }

    function test_aPullThatArrivesShortIsRefused() public {
        FeeNox feeNox = new FeeNox();
        NoxMachineBond b = new NoxMachineBond(
            feeNox,
            treasury,
            settlementAddr,
            juryAddr,
            new address[](0),
            timelock,
            guardian,
            MIN_BOND,
            1_000_000 ether
        );
        bond = b;
        bytes32 selectHash = sha256(hex"00000001000b03910200");
        vm.prank(timelock);
        release = b.publishRelease(selectHash, DIGEST, bytes32(0));
        Rig memory g = newRig();
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, DIGEST);
        feeNox.mint(g.owner, MIN_BOND);
        INoxMachineBondTypes.Registration memory reg = registration(g);
        vm.startPrank(g.owner);
        feeNox.approve(address(b), MIN_BOND);
        vm.expectRevert(
            abi.encodeWithSelector(NoxFlow.FeeCharged.selector, MIN_BOND, MIN_BOND * 97 / 100)
        );
        b.register(reg, q, r, s, new bytes32[](0), MIN_BOND);
        vm.stopPrank();
    }
}
