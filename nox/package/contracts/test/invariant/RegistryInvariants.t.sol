// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxMachineBondTypes as B} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {INoxReleaseRegistry as R} from "../../src/interfaces/INoxReleaseRegistry.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {RegistryFixture} from "../helpers/RegistryFixture.sol";
import {RegistryHandler} from "./RegistryHandler.sol";

/// @notice RELEASE-REGISTRY.md R12 to R14 under random sequences.
contract RegistryInvariants is RegistryFixture {
    RegistryHandler internal handler;

    function setUp() public override {
        super.setUp();
        bytes32[] memory ids = new bytes32[](city.length);
        for (uint256 i; i < city.length; ++i) {
            ids[i] = city[i].machineId;
        }
        handler = new RegistryHandler(registry, jury, bond, anchorId, ids, challenger);
        targetContract(address(handler));
    }

    function _claims() private view returns (R.Claim[2] memory c) {
        c[0] = registry.claimOf(Ids.claim(anchorId, handler.digests(0)));
        c[1] = registry.claimOf(Ids.claim(anchorId, handler.digests(1)));
    }

    /// R12: every NOX the registry holds is credit or a pending challenge's.
    function invariant_registryBalanceSheet() public view {
        assertEq(nox.balanceOf(address(registry)), registry.totalCredit() + registry.held());
    }

    /// R13: held is exactly the fee and stake of the claims under challenge.
    function invariant_heldIsTheOpenChallenges() public view {
        R.Claim[2] memory c = _claims();
        uint256 sum;
        for (uint256 i; i < 2; ++i) {
            if (c[i].state == R.ClaimState.Challenged) sum += c[i].fee + c[i].stake;
        }
        assertEq(registry.held(), sum);
    }

    /// R14: every attester of a refuted digest is slashed, and no claim
    /// has more than MAX_ATTESTERS.
    function invariant_aRefutedDigestLeavesNoAttesterBonded() public view {
        R.Claim[2] memory c = _claims();
        for (uint256 i; i < 2; ++i) {
            assertLe(c[i].attesters.length, 9);
            if (c[i].state != R.ClaimState.Refuted) continue;
            for (uint256 a; a < c[i].attesters.length; ++a) {
                assertEq(uint8(bond.machineOf(c[i].attesters[a]).status), uint8(B.Status.Slashed));
            }
        }
    }

    /// I1 and I8 where attesters are slashed and jurors forfeit seats: the
    /// bond holds at least every bond, and no machine has more locked than
    /// bonded.
    function invariant_bondSolventUnderSlashesAndForfeits() public view {
        uint256 bonds;
        for (uint256 i; i < city.length; ++i) {
            B.Machine memory m = bond.machineOf(city[i].machineId);
            assertLe(m.locked, m.bond);
            bonds += m.bond;
        }
        assertEq(bonds, bond.totalBonded());
        assertGe(nox.balanceOf(address(bond)), bonds);
    }

    /// I21 where registry verdicts are appealed: the jury holds exactly its
    /// appeal deposits and its credit.
    function invariant_juryHoldsItsDepositsAndCreditUnderAppeals() public view {
        assertEq(nox.balanceOf(address(jury)), jury.held() + jury.totalCredit());
    }
}
