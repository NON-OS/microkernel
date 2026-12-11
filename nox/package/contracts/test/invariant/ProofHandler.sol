// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {NoxJury} from "../../src/NoxJury.sol";
import {NoxMachineBond} from "../../src/NoxMachineBond.sol";
import {NoxProofBounty} from "../../src/NoxProofBounty.sol";
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {MockNox} from "../helpers/MockNox.sol";
import {AppealWait} from "../helpers/AppealWait.sol";

/// @notice Random posts, commits, reveals, judgements with random votes,
/// appeals with their own random votes, withdrawals and time against
/// NoxProofBounty and its jury. The handler is its own appellant.
contract ProofHandler is AppealWait {
    NoxProofBounty internal proofs;
    NoxJury internal jury;
    NoxMachineBond internal bond;
    bytes32[] public machines;
    address internal poster;
    bytes32[] public bountyIds;

    uint8 internal appealVotes;
    bool internal appealIt;

    constructor(NoxProofBounty p, NoxJury j, NoxMachineBond b, bytes32[] memory m, address who) {
        (proofs, jury, bond, machines, poster) = (p, j, b, m, who);
        MockNox nox = MockNox(address(b.nox()));
        nox.mint(address(this), 1e30);
        nox.approve(address(j), type(uint256).max);
    }

    function count() external view returns (uint256) {
        return bountyIds.length;
    }

    /// @dev A sealed-tests bounty is never sealed here, so its verdicts
    /// take the poster's-default path.
    function post(uint96 reward, bool sealedTests) external {
        uint64 t = uint64(block.timestamp);
        uint256 r = bound(reward, 1, 1e24);
        bytes32 h = keccak256("statement");
        vm.prank(poster);
        if (sealedTests) {
            try proofs.postSealed(h, r, t + 1 days, t + 2 days) returns (bytes32 id) {
                bountyIds.push(id);
            } catch {}
        } else {
            try proofs.post(h, r, t + 1 days, t + 2 days) returns (bytes32 id) {
                bountyIds.push(id);
            } catch {}
        }
    }

    function commit(uint256 which, uint256 who) external {
        if (bountyIds.length == 0) return;
        bytes32 id = bountyIds[which % bountyIds.length];
        bytes32 m = machines[who % machines.length];
        vm.prank(bond.operatorOf(m));
        try proofs.commit(id, m, Ids.proofCommit(id, m, keccak256(abi.encode(m)), id)) {} catch {}
    }

    function reveal(uint256 which, uint256 who) external {
        if (bountyIds.length == 0) return;
        bytes32 id = bountyIds[which % bountyIds.length];
        bytes32 m = machines[who % machines.length];
        vm.prank(bond.operatorOf(m));
        try proofs.reveal(id, m, keccak256(abi.encode(m)), id) {} catch {}
    }

    function judge(uint256 which, uint8 votes, uint8 present, uint8 second, bool appeal) external {
        if (bountyIds.length == 0) return;
        (appealVotes, appealIt) = (second, appeal);
        bytes32 id;
        try proofs.judge(bountyIds[which % bountyIds.length]) returns (bytes32 j) {
            id = j;
        } catch {
            return;
        }
        if (id == bytes32(0)) return;
        INoxJury.Panel memory p = jury.panelOf(id);
        for (uint256 round; round < 2 && p.state != INoxJury.PanelState.Resolved; ++round) {
            if (p.state == INoxJury.PanelState.Failed) return;
            vm.roll(uint256(p.drawBlock) + 1);
            jury.draw(id);
            p = jury.panelOf(id);
            if (p.state != INoxJury.PanelState.Drawn) return;
            _vote(id, p, votes, present);
            p = jury.panelOf(id);
        }
    }

    function _vote(bytes32 id, INoxJury.Panel memory p, uint8 votes, uint8 present) private {
        for (uint256 i; i < 5; ++i) {
            if ((present >> i) & 1 == 0) continue;
            vm.prank(bond.operatorOf(p.jurors[i]));
            jury.commitVote(id, p.jurors[i], Ids.voteCommit(id, p.jurors[i], votes, bytes32(i)));
        }
        vm.warp(p.commitEnd);
        for (uint256 i; i < 5; ++i) {
            if ((present >> i) & 1 == 0) continue;
            vm.prank(bond.operatorOf(p.jurors[i]));
            jury.revealVote(id, p.jurors[i], votes, bytes32(i));
        }
        vm.warp(p.revealEnd);
        jury.resolve(id);
        if (!appealIt || jury.decisionOf(id).state != INoxJury.DecisionState.Appealable) {
            return settleAppeal(jury, id);
        }
        appealIt = false;
        bytes32 a = jury.appeal(id);
        INoxJury.Panel memory ap = jury.panelOf(a);
        vm.roll(uint256(ap.drawBlock) + 1);
        jury.draw(a);
        ap = jury.panelOf(a);
        if (ap.state == INoxJury.PanelState.Drawn) _vote(a, ap, appealVotes, 0x1f);
    }

    function withdrawJury() external {
        try jury.withdrawCredit(address(this)) {} catch {}
    }

    function wait(uint32 s) external {
        vm.warp(block.timestamp + bound(s, 0, 3 days));
    }

    function withdraw(uint256 who) external {
        address a = who % 2 == 0 ? poster : bond.ownerOf(machines[who % machines.length]);
        vm.prank(a);
        try proofs.withdrawCredit(a) {} catch {}
    }
}
