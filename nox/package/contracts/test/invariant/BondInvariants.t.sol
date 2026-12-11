// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {BondFixture} from "../helpers/BondFixture.sol";
import {MockNox} from "../helpers/MockNox.sol";
import {BondHandler} from "./BondHandler.sol";

/// @notice INVARIANTS.md I19 under random top-ups, warms, exits and time.
contract BondInvariants is BondFixture {
    BondHandler internal handler;

    function setUp() public override {
        super.setUp();
        bytes32[] memory ids = new bytes32[](3);
        address[] memory own = new address[](3);
        for (uint256 i; i < 3; ++i) {
            Rig memory g = registered(MIN_BOND);
            (ids[i], own[i]) = (g.machineId, g.owner);
        }
        handler = new BondHandler(bond, MockNox(address(nox)), ids, own);
        targetContract(address(handler));
    }

    /// I19: no warming bond is drawn, and no warming bond waits longer than
    /// one WARMUP; each draw weight follows the capped rule of J2.
    function invariant_warmingBondIsNeverDrawn() public {
        uint256 still;
        uint256 drawn;
        for (uint256 i; i < handler.count(); ++i) {
            bytes32 id = handler.machineIds(i);
            INoxMachineBondTypes.Machine memory m = bond.machineOf(id);
            uint256 w = bond.warming(id);
            if (m.status != INoxMachineBondTypes.Status.Active) assertEq(w, 0);
            assertLe(w, m.bond);
            if (w != 0) assertLe(bond.warmAt(id), vm.getBlockTimestamp() + bond.WARMUP());
            still += w;
            assertEq(bond.drawn(id), ruleWeight(id), "J2 draw weight");
            drawn += bond.drawn(id);
        }
        assertLe(drawn, bond.totalActiveBond() - still);
        assertEq(liveWeight(), drawn);
    }
}
