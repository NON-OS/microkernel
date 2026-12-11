// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Vm} from "forge-std/Vm.sol";
import {INoxMachineBondTypes as B} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {BondFixture} from "../helpers/BondFixture.sol";

/// @notice The bond's logs through a machine's life: registered and
/// warming, topped up, warmed, locked and unlocked, forfeiting a seat,
/// exiting and withdrawn, or slashed, and credit withdrawn, field by field.
contract BondEventsTest is BondFixture {
    Rig internal g;

    function setUp() public override {
        super.setUp();
        g = newRig();
    }

    function _at(uint256 delay) private view returns (uint64) {
        // The fixture's clock is a fixed date well inside uint64.
        // forge-lint: disable-next-line(unsafe-typecast)
        return uint64(vm.getBlockTimestamp() + delay);
    }

    /// @dev The one log `sig` the bond left in `logs`.
    function _one(Vm.Log[] memory logs, bytes32 sig) private view returns (Vm.Log memory l) {
        uint256 n;
        for (uint256 i; i < logs.length; ++i) {
            if (logs[i].emitter == address(bond) && logs[i].topics[0] == sig) {
                (l, n) = (logs[i], n + 1);
            }
        }
        assertEq(n, 1, "exactly one such log");
    }

    function test_aRegistrationWarmsAndIsLogged() public {
        vm.recordLogs();
        register(g, MIN_BOND);
        Vm.Log[] memory logs = vm.getRecordedLogs();
        Vm.Log memory l = _one(logs, B.Registered.selector);
        assertEq(l.topics[1], g.machineId);
        assertEq(l.topics[2], bytes32(uint256(uint160(g.operator))));
        assertEq(l.topics[3], bytes32(uint256(uint160(g.owner))));
        assertEq(l.data, abi.encode(release, MIN_BOND));
        l = _one(logs, B.Warming.selector);
        assertEq(l.topics[1], g.machineId);
        assertEq(l.data, abi.encode(MIN_BOND, _at(bond.WARMUP())));
    }

    function test_aTopUpWarmsAndLocksAreLogged() public {
        register(g, MIN_BOND);
        mint(g.owner, 500 ether);
        vm.prank(g.owner);
        nox.approve(address(bond), 500 ether);
        vm.expectEmit(address(bond));
        emit B.Warming(g.machineId, MIN_BOND + 500 ether, _at(bond.WARMUP()));
        vm.expectEmit(address(bond));
        emit B.BondChanged(g.machineId, MIN_BOND + 500 ether, 0);
        vm.prank(g.owner);
        bond.topUpBond(g.machineId, 500 ether);
        vm.warp(_at(bond.WARMUP()));
        vm.expectEmit(address(bond));
        emit B.Warmed(g.machineId, MIN_BOND + 500 ether);
        bond.warm(g.machineId);
        vm.expectEmit(address(bond));
        emit B.BondChanged(g.machineId, MIN_BOND + 500 ether, 100 ether);
        vm.prank(settlementAddr);
        bond.lock(g.machineId, 100 ether);
        vm.expectEmit(address(bond));
        emit B.BondChanged(g.machineId, MIN_BOND + 500 ether, 0);
        vm.prank(settlementAddr);
        bond.unlock(g.machineId, 100 ether);
    }

    function test_aForfeitedSeatIsLogged() public {
        register(g, MIN_BOND);
        bytes32[] memory losers = new bytes32[](1);
        losers[0] = g.machineId;
        address[] memory winners = new address[](1);
        winners[0] = makeAddr("winner");
        nextEpoch();
        vm.prank(juryAddr);
        bond.seat(g.machineId, 100 ether);
        vm.expectEmit(address(bond));
        emit B.Forfeited(g.machineId, 100 ether);
        vm.expectEmit(address(bond));
        emit B.BondChanged(g.machineId, MIN_BOND - 100 ether, 0);
        vm.prank(juryAddr);
        bond.forfeit(losers, 100 ether, winners);
    }

    function test_anExitAndItsWithdrawalAreLogged() public {
        register(g, MIN_BOND);
        vm.expectEmit(address(bond));
        emit B.ExitRequested(g.machineId, _at(bond.EXIT_DELAY()));
        vm.prank(g.owner);
        bond.requestExit(g.machineId);
        vm.warp(_at(bond.EXIT_DELAY()));
        vm.expectEmit(address(bond));
        emit B.BondWithdrawn(g.machineId, g.owner, MIN_BOND);
        vm.prank(g.owner);
        bond.withdrawBond(g.machineId);
        vm.expectEmit(address(bond));
        emit B.CreditWithdrawn(g.owner, treasury, MIN_BOND);
        vm.prank(g.owner);
        bond.withdrawCredit(treasury);
    }

    function test_aSlashIsLogged() public {
        register(g, MIN_BOND);
        address prover = makeAddr("prover");
        vm.expectEmit(address(bond));
        emit B.Slashed(g.machineId, uint8(B.SlashReason.LostJury), prover, MIN_BOND);
        vm.expectEmit(address(bond));
        emit B.BondChanged(g.machineId, 0, 0);
        vm.prank(settlementAddr);
        bond.slashFor(g.machineId, prover);
    }
}
