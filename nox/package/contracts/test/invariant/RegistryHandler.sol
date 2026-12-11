// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {NoxJury} from "../../src/NoxJury.sol";
import {NoxMachineBond} from "../../src/NoxMachineBond.sol";
import {NoxReleaseRegistry} from "../../src/NoxReleaseRegistry.sol";
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {AppealWait} from "../helpers/AppealWait.sol";

/// @notice Random attestations, challenges, jury votes, lock releases,
/// withdrawals and time against one anchored release with two digests.
contract RegistryHandler is AppealWait {
    NoxReleaseRegistry internal registry;
    NoxJury internal jury;
    NoxMachineBond internal bond;
    bytes32 internal anchorId;
    bytes32[] public machines;
    address internal challenger;
    bytes32[2] public digests = [keccak256("good"), keccak256("bad")];
    bytes32[] internal pending;
    uint256 public resolved;

    constructor(
        NoxReleaseRegistry r,
        NoxJury j,
        NoxMachineBond b,
        bytes32 a,
        bytes32[] memory m,
        address c
    ) {
        (registry, jury, bond, anchorId, machines, challenger) = (r, j, b, a, m, c);
    }

    function attest(uint256 who, uint256 which) external {
        bytes32 m = machines[who % machines.length];
        vm.prank(bond.operatorOf(m));
        try registry.attest(anchorId, m, digests[which % 2]) {} catch {}
    }

    function challenge(uint256 which) external {
        vm.prank(challenger);
        try registry.challenge(anchorId, digests[which % 2]) returns (bytes32 id) {
            pending.push(id);
        } catch {}
    }

    function judge(uint8 votes, uint8 present) external {
        if (pending.length == 0) return;
        bytes32 id = pending[pending.length - 1];
        INoxJury.Panel memory p = jury.panelOf(id);
        if (p.state == INoxJury.PanelState.Open) {
            vm.roll(uint256(p.drawBlock) + 1);
            jury.draw(id);
            p = jury.panelOf(id);
        }
        if (p.state != INoxJury.PanelState.Drawn) return pending.pop();
        for (uint256 i; i < 5; ++i) {
            if ((present >> i) & 1 == 0) continue;
            vm.prank(bond.operatorOf(p.jurors[i]));
            uint256 v = (votes >> i) & 1;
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
        settleAppeal(jury, id);
        INoxJury.PanelState s = jury.panelOf(id).state;
        if (s == INoxJury.PanelState.Resolved || s == INoxJury.PanelState.Failed) {
            pending.pop();
            ++resolved;
        }
    }

    function release(uint256 who, uint32 later) external {
        vm.warp(block.timestamp + bound(later, 0, 10 days));
        try registry.releaseLock(anchorId, machines[who % machines.length]) {} catch {}
    }

    function withdraw(uint256 who) external {
        address a = who % 2 == 0 ? challenger : bond.ownerOf(machines[who % machines.length]);
        vm.prank(a);
        try registry.withdrawCredit(a) {} catch {}
    }

    function token() external view returns (IERC20) {
        return registry.nox();
    }
}
