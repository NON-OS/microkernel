// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice INVARIANTS.md I6 and GOVERNANCE.md: random calls to every
/// function of the settlement and the bond, from any sender but the
/// timelock, never move a parameter.
contract ParameterInvariants is WorkFixture {
    uint256 internal minBond;
    uint256 internal bondCap;
    uint256 internal fee;
    uint256 internal juryFee;
    uint256 internal settleCap;

    function setUp() public override {
        super.setUp();
        grow(3);
        targetContract(address(work));
        targetContract(address(bond));
        excludeSender(timelock);
        (minBond, bondCap) = (bond.minBond(), bond.cap());
        (fee, juryFee, settleCap) = (work.feeBps(), work.juryFee(), work.cap());
    }

    function invariant_theFeeNeverMovesWithoutTheTimelock() public view {
        assertEq(work.feeBps(), fee);
        assertEq(work.juryFee(), juryFee);
        assertEq(work.cap(), settleCap);
    }

    function invariant_bondParametersNeverMoveWithoutTheTimelock() public view {
        assertEq(bond.minBond(), minBond);
        assertEq(bond.cap(), bondCap);
    }
}
