// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {BondFixture} from "../helpers/BondFixture.sol";

/// @notice THREAT-MODEL X2: there is no software fallback for P-256. On a
/// chain without the P256VERIFY precompile (before Fusaka) the call answers
/// empty, which the bond reads as a bad signature, so a valid quote fails
/// closed instead of passing open.
contract AttackP256Test is BondFixture {
    function _attempt() private returns (Rig memory g) {
        g = newRig();
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, DIGEST);
        INoxMachineBondTypes.Registration memory reg = registration(g);
        mint(g.owner, MIN_BOND);
        vm.startPrank(g.owner);
        nox.approve(address(bond), MIN_BOND);
        bond.register(reg, q, r, s, new bytes32[](0), MIN_BOND);
        vm.stopPrank();
    }

    /// forge-config: default.evm_version = "prague"
    function test_attack_withoutThePrecompileEveryQuoteIsRefused() public {
        vm.expectRevert(INoxMachineBondTypes.BadQuoteSignature.selector);
        this.attempt();
    }

    function test_attack_withThePrecompileTheSameQuotePasses() public {
        Rig memory g = this.attempt();
        assertEq(bond.machineOf(g.machineId).bond, MIN_BOND);
    }

    function attempt() external returns (Rig memory) {
        return _attempt();
    }
}
