// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {Statements} from "../../src/lib/Statements.sol";
import {BondFixture} from "../helpers/BondFixture.sol";

contract BondSlashTest is BondFixture {
    address internal prover = makeAddr("prover");

    function test_equivocationSlashesTheWholeBondHalfToTheProver() public {
        Rig memory liar = registered(4_000 ether);
        Rig memory honest = registered(2_000 ether);
        Statements.Statement memory a = statement(liar, Statements.SCORE, "pack", 1, "score 91");
        Statements.Statement memory b = statement(liar, Statements.SCORE, "pack", 1, "score 64");
        bytes memory sigA = sign(liar, a);
        bytes memory sigB = sign(liar, b);
        vm.prank(prover);
        bond.proveEquivocation(a, sigA, b, sigB);

        INoxMachineBondTypes.Machine memory m = bond.machineOf(liar.machineId);
        assertEq(uint8(m.status), uint8(INoxMachineBondTypes.Status.Slashed));
        assertEq(m.bond, 0);
        assertEq(bond.credit(prover), 2_000 ether);
        assertEq(bond.pendingRewards(honest.machineId), 2_000 ether);
        assertEq(bond.drawWeight() + bond.warming(honest.machineId), 2_000 ether);
        bond.claimRewards(honest.machineId);
        assertEq(bond.credit(honest.owner), 2_000 ether);
    }

    function test_differentSlotsOrAForgedSignatureAreNotLying() public {
        Rig memory g = registered(MIN_BOND);
        Rig memory other = registered(MIN_BOND);
        Statements.Statement memory a = statement(g, Statements.RECEIPT, "job", 1, "x");
        Statements.Statement memory b = statement(g, Statements.RECEIPT, "job", 2, "y");
        bytes memory sigA = sign(g, a);
        bytes memory sigB = sign(g, b);
        vm.expectRevert(INoxMachineBondTypes.NotLying.selector);
        bond.proveEquivocation(a, sigA, b, sigB);
        b.seq = 1;
        bytes memory forged = sign(other, b);
        vm.expectRevert(INoxMachineBondTypes.BadSignature.selector);
        bond.proveEquivocation(a, sigA, b, forged);
    }

    function test_contradictionWithItsOwnQuoteIsSlashed() public {
        Rig memory g = registered(MIN_BOND);
        Statements.Statement memory s = statement(g, Statements.RECEIPT, "job", 1, "out");
        bytes memory sig = sign(g, s);
        vm.expectRevert(INoxMachineBondTypes.NotLying.selector);
        bond.proveContradiction(s, sig);
        s.release = keccak256("an image it never attested");
        sig = sign(g, s);
        vm.prank(prover);
        bond.proveContradiction(s, sig);
        assertEq(bond.credit(prover), MIN_BOND / 2);
        assertEq(bond.credit(treasury), MIN_BOND / 2);
    }

    function test_namingAnAttestationNeverMadeIsAContradiction() public {
        Rig memory g = registered(MIN_BOND);
        Statements.Statement memory s = statement(g, Statements.SCORE, "pack", 1, "s");
        s.attestation = 1;
        bond.proveContradiction(s, sign(g, s));
        assertEq(
            uint8(bond.machineOf(g.machineId).status), uint8(INoxMachineBondTypes.Status.Slashed)
        );
    }

    function test_aMachineIsSlashedOnceAndItsTpmNeverReturns() public {
        Rig memory g = registered(MIN_BOND);
        vm.prank(juryAddr);
        bond.slashFor(g.machineId, prover);
        vm.prank(juryAddr);
        vm.expectRevert(
            abi.encodeWithSelector(INoxMachineBondTypes.NothingToSlash.selector, g.machineId)
        );
        bond.slashFor(g.machineId, prover);
        vm.expectRevert(
            abi.encodeWithSelector(INoxMachineBondTypes.AlreadyRegistered.selector, g.machineId)
        );
        this.registerAgain(g);
    }

    function registerAgain(Rig memory g) external {
        register(g, MIN_BOND);
    }

    function test_onlyTheSettlementOrJurySlashForAJury() public {
        Rig memory g = registered(MIN_BOND);
        vm.expectRevert(INoxMachineBondTypes.NotLocker.selector);
        bond.slashFor(g.machineId, prover);
    }

    function test_anExitingMachineIsStillSlashable() public {
        Rig memory g = registered(MIN_BOND);
        vm.prank(g.owner);
        bond.requestExit(g.machineId);
        vm.prank(settlementAddr);
        assertEq(bond.slashFor(g.machineId, prover), MIN_BOND);
    }

    function test_slashVoidsLocksAndLaterUnlocksAreHarmless() public {
        Rig memory g = registered(MIN_BOND);
        vm.prank(settlementAddr);
        bond.lock(g.machineId, 300 ether);
        vm.prank(settlementAddr);
        bond.slashFor(g.machineId, prover);
        vm.prank(settlementAddr);
        bond.unlock(g.machineId, 300 ether);
        assertEq(bond.machineOf(g.machineId).locked, 0);
    }
}
