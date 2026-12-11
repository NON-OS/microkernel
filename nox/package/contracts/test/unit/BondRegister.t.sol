// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {BondFixture} from "../helpers/BondFixture.sol";

contract BondRegisterTest is BondFixture {
    function test_registersAMachineFromItsQuote() public {
        Rig memory g = registered(MIN_BOND);
        INoxMachineBondTypes.Machine memory m = bond.machineOf(g.machineId);
        assertEq(uint8(m.status), uint8(INoxMachineBondTypes.Status.Active));
        assertEq(m.operator, g.operator);
        assertEq(m.owner, g.owner);
        assertEq(m.bond, MIN_BOND);
        assertEq(bond.attestedRelease(g.machineId, 0), release);
        assertEq(bond.drawWeight(), 0, "no draw weight before the warm-up");
        assertEq(bond.warming(g.machineId), MIN_BOND);
        vm.expectRevert(abi.encodeWithSignature("TargetOutOfRange(uint256)", 0));
        bond.sample(0);
        vm.warp(vm.getBlockTimestamp() + bond.WARMUP());
        bond.warm(g.machineId);
        nextEpoch();
        assertEq(bond.sample(0), g.machineId);
        assertEq(nox.balanceOf(address(bond)), MIN_BOND);
    }

    function _attempt(Rig memory g, bytes memory q, bytes32 r, bytes32 s, bytes4 err) private {
        INoxMachineBondTypes.Registration memory reg = registration(g);
        mint(g.owner, MIN_BOND);
        vm.startPrank(g.owner);
        nox.approve(address(bond), MIN_BOND);
        vm.expectPartialRevert(err);
        bond.register(reg, q, r, s, new bytes32[](0), MIN_BOND);
        vm.stopPrank();
    }

    function test_refusesAnUnenrolledKey() public {
        Rig memory g = newRig();
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, DIGEST);
        _attempt(g, q, r, s, INoxMachineBondTypes.NotEnrolled.selector);
    }

    function test_refusesAQuoteOfAnotherImage() public {
        Rig memory g = newRig();
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, keccak256("modified kernel"));
        _attempt(g, q, r, s, INoxMachineBondTypes.QuoteMismatch.selector);
    }

    function test_refusesAQuoteSignedByAnotherKey() public {
        Rig memory g = newRig();
        enrol(g);
        (bytes memory q,,) = quoteFor(g, DIGEST);
        (bytes32 r, bytes32 s) = vm.signP256(g.akKey + 1, sha256(q));
        _attempt(g, q, r, s, INoxMachineBondTypes.BadQuoteSignature.selector);
    }

    function test_refusesAQuoteForAnotherOperator() public {
        Rig memory g = newRig();
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, DIGEST);
        g.operator = makeAddr("front-runner");
        _attempt(g, q, r, s, INoxMachineBondTypes.QuoteMismatch.selector);
    }

    function test_refusesAStaleQuote() public {
        Rig memory g = newRig();
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, DIGEST);
        vm.roll(vm.getBlockNumber() + 300);
        INoxMachineBondTypes.Registration memory reg = registration(g);
        reg.refBlock = uint64(block.number - 300 - 1);
        vm.expectRevert(
            abi.encodeWithSelector(INoxMachineBondTypes.StaleRefBlock.selector, reg.refBlock)
        );
        bond.register(reg, q, r, s, new bytes32[](0), MIN_BOND);
    }

    function test_refusesARevokedRelease() public {
        vm.prank(guardian);
        bond.revokeRelease(release);
        Rig memory g = newRig();
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, DIGEST);
        _attempt(g, q, r, s, INoxMachineBondTypes.ReleaseNotLive.selector);
    }

    function test_oneTpmIsOneMachine() public {
        Rig memory g = registered(MIN_BOND);
        g.akKey += 7;
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, DIGEST);
        _attempt(g, q, r, s, INoxMachineBondTypes.AlreadyRegistered.selector);
    }

    function test_refusesASmallBondAndOneOverTheCap() public {
        Rig memory g = newRig();
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, DIGEST);
        INoxMachineBondTypes.Registration memory reg = registration(g);
        vm.expectRevert(
            abi.encodeWithSelector(INoxMachineBondTypes.BondTooSmall.selector, 1, MIN_BOND)
        );
        bond.register(reg, q, r, s, new bytes32[](0), 1);
        vm.expectPartialRevert(INoxMachineBondTypes.OverCap.selector);
        bond.register(reg, q, r, s, new bytes32[](0), 2_000_000 ether);
    }
}
