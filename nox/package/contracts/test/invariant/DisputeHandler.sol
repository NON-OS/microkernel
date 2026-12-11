// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {NoxJury} from "../../src/NoxJury.sol";
import {NoxMachineBond} from "../../src/NoxMachineBond.sol";
import {NoxWorkSettlement} from "../../src/NoxWorkSettlement.sol";
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {AppealWait} from "../helpers/AppealWait.sol";
import {MockNox} from "../helpers/MockNox.sol";

/// @notice Escrowed sales the buyer contests: each juror votes its own
/// random bit, some do not reveal, and some verdicts are appealed with the
/// appeal panel's own random bits. The handler is buyer and appellant.
contract DisputeHandler is AppealWait {
    NoxWorkSettlement internal work;
    NoxJury internal jury;
    NoxMachineBond internal bond;
    bytes32[] internal escrowed;
    uint256 public disputes;

    constructor(NoxWorkSettlement w, NoxJury j, NoxMachineBond b, bytes32[] memory e) {
        (work, jury, bond, escrowed) = (w, j, b, e);
        MockNox nox = MockNox(address(b.nox()));
        nox.mint(address(this), 1e30);
        nox.approve(address(w), type(uint256).max);
        nox.approve(address(j), type(uint256).max);
    }

    function dispute(uint256 which, uint8 votes, uint8 present, uint8 second, bool appeal)
        external
    {
        bytes32 orderId;
        try work.buyEscrowed(escrowed[which % escrowed.length], type(uint256).max) returns (
            bytes32 o
        ) {
            orderId = o;
        } catch {
            return;
        }
        work.contest(orderId);
        ++disputes;
        bytes32 id = Ids.jury(address(jury), 2, orderId, 0);
        INoxJury.Panel memory p = jury.panelOf(id);
        for (uint256 round; round < 2 && p.state == INoxJury.PanelState.Open; ++round) {
            vm.roll(uint256(p.drawBlock) + 1);
            jury.draw(id);
            p = jury.panelOf(id);
            if (p.state != INoxJury.PanelState.Drawn) return;
            _vote(id, p, votes, present);
            p = jury.panelOf(id);
        }
        if (jury.decisionOf(id).state != INoxJury.DecisionState.Appealable) return;
        if (!appeal) return settleAppeal(jury, id);
        bytes32 a = jury.appeal(id);
        INoxJury.Panel memory ap = jury.panelOf(a);
        vm.roll(uint256(ap.drawBlock) + 1);
        jury.draw(a);
        ap = jury.panelOf(a);
        if (ap.state == INoxJury.PanelState.Drawn) _vote(a, ap, second, 0x1f);
    }

    /// @dev Juror i votes bit i of `votes`, and reveals when bit i of
    /// `present` is set.
    function _vote(bytes32 id, INoxJury.Panel memory p, uint8 votes, uint8 present) private {
        for (uint256 i; i < 5; ++i) {
            if ((present >> i) & 1 == 0) continue;
            uint256 v = (votes >> i) & 1;
            vm.prank(bond.operatorOf(p.jurors[i]));
            jury.commitVote(id, p.jurors[i], Ids.voteCommit(id, p.jurors[i], v, bytes32(i)));
        }
        vm.warp(p.commitEnd);
        for (uint256 i; i < 5; ++i) {
            if ((present >> i) & 1 == 0) continue;
            vm.prank(bond.operatorOf(p.jurors[i]));
            jury.revealVote(id, p.jurors[i], (votes >> i) & 1, bytes32(i));
        }
        vm.warp(p.revealEnd);
        jury.resolve(id);
    }

    function withdrawAll() external {
        try work.withdrawCredit(address(this)) {} catch {}
        try jury.withdrawCredit(address(this)) {} catch {}
        try bond.withdrawCredit(address(this)) {} catch {}
    }
}
