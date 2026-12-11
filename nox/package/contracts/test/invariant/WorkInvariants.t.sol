// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";
import {DisputeHandler} from "./DisputeHandler.sol";
import {WorkHandler} from "./WorkHandler.sol";

/// @notice INVARIANTS.md I1, I2, I3, I8, I11 and I13 under random sequences of
/// purchases, escrow, contested escrow judged and appealed at random,
/// channels, bounties, withdrawals and time.
contract WorkInvariants is WorkFixture {
    WorkHandler internal handler;
    DisputeHandler internal disputes;
    uint256 internal supply;

    function setUp() public override {
        super.setUp();
        grow(9);
        bytes32[] memory paid = new bytes32[](2);
        bytes32[] memory escrowed = new bytes32[](2);
        paid[0] = listed(city[0], listing(1, 1, 7 ether, makeAddr("creator a"), bytes32(0)));
        paid[1] = listed(city[1], listing(2, 1, 333 ether, makeAddr("creator b"), bytes32(0)));
        escrowed[0] = listed(city[2], listing(1, 3, 91 ether, makeAddr("creator c"), bytes32(0)));
        escrowed[1] = listed(city[0], listing(2, 3, 1 ether, makeAddr("creator a"), bytes32(0)));
        handler = new WorkHandler(work, nox, paid, escrowed);
        targetContract(address(handler));
        disputes = new DisputeHandler(work, jury, bond, escrowed);
        targetContract(address(disputes));
        supply = nox.totalSupply();
    }

    /// I3: no call sequence raises or lowers the NOX supply.
    function invariant_noMint() public view {
        assertEq(nox.totalSupply(), supply);
    }

    /// I2: every NOX the settlement holds is credit, held or pooled.
    function invariant_settlementBalanceSheet() public view {
        assertEq(nox.balanceOf(address(work)), work.totalCredit() + work.held() + work.pooled());
    }

    /// I13: a channel never settles more than its deposit.
    function invariant_channelsNeverOverSettle() public view {
        for (uint256 i;; ++i) {
            try handler.channelIds(i) returns (bytes32 id) {
                assertLe(work.settled(id), work.deposited(id));
            } catch {
                break;
            }
        }
    }

    /// I1, I8, I11: the bond holds every bond and credit, no machine has
    /// more locked than bonded, and the draw weight is the sum of the
    /// weights the capped rule of J2 gives (I19).
    function invariant_bondSolvencyAndLocks() public {
        uint256 bonds;
        for (uint256 i; i < city.length; ++i) {
            INoxMachineBondTypes.Machine memory m = bond.machineOf(city[i].machineId);
            assertLe(m.locked, m.bond);
            bonds += m.bond;
        }
        assertEq(bonds, bond.totalBonded());
        assertGe(nox.balanceOf(address(bond)), bonds);
        uint256 drawn;
        for (uint256 i; i < city.length; ++i) {
            bytes32 id = city[i].machineId;
            assertEq(bond.drawn(id), ruleWeight(id), "J2 draw weight");
            drawn += bond.drawn(id);
        }
        assertEq(liveWeight(), drawn);
    }
}
