// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {NoxJury} from "../../src/NoxJury.sol";
import {NoxMachineBond} from "../../src/NoxMachineBond.sol";
import {NoxWorkSettlement} from "../../src/NoxWorkSettlement.sol";
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {INoxProofBounty} from "../../src/interfaces/INoxProofBounty.sol";
import {INoxReleaseRegistry} from "../../src/interfaces/INoxReleaseRegistry.sol";
import {IWorkEvents} from "../../src/interfaces/IWorkEvents.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {AppealFixture} from "../helpers/AppealFixture.sol";

/// @notice The jury's, registry's, proof bounty's and bond's refusals that
/// no other test names: a second or empty vote, a vote by a machine not on
/// the panel, an id nobody opened, and a contract built unpaired.
contract JuryRefusalsTest is AppealFixture {
    bytes32 internal constant NOTHING = keccak256("nothing");
    bytes32 internal constant SALT = keccak256("salt");

    function _drawn() private returns (INoxJury.Panel memory p) {
        vm.roll(block.number + 6);
        jury.draw(juryId);
        p = jury.panelOf(juryId);
    }

    function test_aJurorVotesOnceAndNotEmpty() public {
        INoxJury.Panel memory p = _drawn();
        (bytes32 m, address op) = (p.jurors[0], rigOf[p.jurors[0]].operator);
        bytes32 c = Ids.voteCommit(juryId, m, 1, SALT);
        vm.startPrank(op);
        jury.commitVote(juryId, m, c);
        vm.expectRevert(INoxJury.AlreadyVoted.selector);
        jury.commitVote(juryId, m, c);
        vm.stopPrank();
        bytes32 m1 = p.jurors[1];
        vm.prank(rigOf[m1].operator);
        vm.expectRevert(INoxJury.AlreadyVoted.selector);
        jury.commitVote(juryId, m1, bytes32(0));
        vm.warp(p.commitEnd);
        vm.startPrank(op);
        jury.revealVote(juryId, m, 1, SALT);
        vm.expectRevert(INoxJury.AlreadyVoted.selector);
        jury.revealVote(juryId, m, 1, SALT);
        vm.stopPrank();
    }

    function test_aMachineOffThePanelCannotVote() public {
        _drawn();
        vm.prank(seller.operator);
        vm.expectRevert(INoxJury.NotJuror.selector);
        jury.commitVote(juryId, seller.machineId, keccak256("vote"));
    }

    function test_idsNobodyOpenedAreNamed() public {
        // A draw names only the panel at the head of the queue (review J1).
        vm.expectRevert(INoxJury.NotFirst.selector);
        jury.draw(NOTHING);
        address[] memory none;
        vm.startPrank(address(jury));
        vm.expectRevert(abi.encodeWithSelector(INoxReleaseRegistry.UnknownJury.selector, NOTHING));
        registry.onVerdict(NOTHING, 0, false, none);
        vm.expectRevert(abi.encodeWithSelector(INoxProofBounty.UnknownJury.selector, NOTHING));
        proofs.onVerdict(NOTHING, 0, false, none);
        vm.stopPrank();
        vm.expectRevert(
            abi.encodeWithSelector(INoxMachineBondTypes.UnknownMachine.selector, NOTHING)
        );
        bond.topUpBond(NOTHING, 1 ether);
        vm.expectRevert(abi.encodeWithSelector(INoxReleaseRegistry.NotAttested.selector, NOTHING));
        registry.releaseLock(NOTHING, NOTHING);
    }

    /// The settlement and the jury each refuse a bond that does not name
    /// them, and the jury refuses a settlement that names another jury and a
    /// client the bond does not know.
    function test_aContractBuiltUnpairedIsRefused() public {
        vm.expectRevert(IWorkEvents.NotPaired.selector);
        new NoxWorkSettlement(nox, bond, jury, treasury, timelock, guardian, FEE_BPS, JURY_FEE, CAP);
        address[] memory clients = new address[](0);
        vm.expectRevert(INoxJury.NotPaired.selector);
        new NoxJury(bond, address(work), clients);
        vm.expectRevert(INoxJury.NotPaired.selector);
        new NoxJury(bond, address(0), clients);
        address next = vm.computeCreateAddress(address(this), vm.getNonce(address(this)) + 1);
        NoxMachineBond other = new NoxMachineBond(
            nox, treasury, address(work), next, clients, timelock, guardian, MIN_BOND, CAP
        );
        vm.expectRevert(INoxJury.NotPaired.selector);
        new NoxJury(other, address(work), clients);
        address[] memory stranger = new address[](1);
        stranger[0] = makeAddr("stranger");
        next = vm.computeCreateAddress(address(this), vm.getNonce(address(this)) + 1);
        other = new NoxMachineBond(
            nox, treasury, settlementAddr, next, clients, timelock, guardian, MIN_BOND, CAP
        );
        vm.mockCall(settlementAddr, abi.encodeWithSignature("jury()"), abi.encode(next));
        vm.expectRevert(INoxJury.NotPaired.selector);
        new NoxJury(other, settlementAddr, stranger);
    }
}
