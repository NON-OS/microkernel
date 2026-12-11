// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxProofBounty as P} from "../../src/interfaces/INoxProofBounty.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";
import {ProofHandler} from "./ProofHandler.sol";

/// @notice PROOF-BOUNTY.md P14 to P16, and INVARIANTS I21 for the jury,
/// under random sequences with appeals.
contract ProofInvariants is WorkFixture {
    ProofHandler internal handler;
    address internal poster = makeAddr("poster");

    function setUp() public override {
        super.setUp();
        grow(14);
        bytes32[] memory ids = new bytes32[](city.length);
        for (uint256 i; i < city.length; ++i) {
            ids[i] = city[i].machineId;
        }
        handler = new ProofHandler(proofs, jury, bond, ids, poster);
        mint(poster, 1e30);
        vm.prank(poster);
        nox.approve(address(proofs), type(uint256).max);
        targetContract(address(handler));
    }

    /// I21: the jury holds exactly its appeal deposits and its credit.
    function invariant_juryHoldsItsDepositsAndCredit() public view {
        assertEq(nox.balanceOf(address(jury)), jury.held() + jury.totalCredit());
    }

    /// P14: every NOX it holds is credit or an open bounty's.
    function invariant_proofBalanceSheet() public view {
        assertEq(nox.balanceOf(address(proofs)), proofs.totalCredit() + proofs.held());
    }

    /// P15 and P16: held is exactly the reward and fee of the bounties not
    /// closed, and every bond lock is a claim on one of them.
    function invariant_heldAndLocksAreTheOpenBounties() public view {
        (uint256 held, uint256 claims) = (0, 0);
        for (uint256 i; i < handler.count(); ++i) {
            P.Bounty memory b = proofs.bountyOf(handler.bountyIds(i));
            if (b.state == P.State.Closed) continue;
            held += b.reward + b.juryFee;
            claims += b.claims;
        }
        assertEq(proofs.held(), held);
        uint256 locked;
        for (uint256 i; i < city.length; ++i) {
            locked += bond.machineOf(city[i].machineId).locked;
        }
        assertEq(locked, claims * bond.seatLock());
    }
}
