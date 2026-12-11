// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {INoxMachineBond} from "../../src/interfaces/INoxMachineBond.sol";
import {INoxProofBounty} from "../../src/interfaces/INoxProofBounty.sol";
import {INoxReleaseRegistry} from "../../src/interfaces/INoxReleaseRegistry.sol";
import {Ids} from "../../src/lib/Ids.sol";

/// @notice Version 1.2's ids and calls as the OS builds them
/// (userland/nonos_nox_work/tests/v12.rs), held to the contracts' Ids and
/// abi.encodeCall through the fixture both sides read.
contract V12ParityTest is Test {
    address internal constant REGISTRY = 0xcfCFcfCfcFCFcFCfCfCFcFCfcfcfcfcfcfCfCfCf;
    address internal constant BOUNTIES = 0xdCDcdCdCdCdcdcdcdCDCDcdcDCDCDCDcDCDCdCdc;
    address internal constant WHO = 0xbBbBBBBbbBBBbbbBbbBbbbbBBbBbbbbBbBbbBBbB;
    mapping(string => bytes) internal want;

    function setUp() public {
        vm.chainId(31_337);
        string memory path = "../../../userland/nonos_nox_work/tests/fixtures/v12_calls.txt";
        string[] memory lines = vm.split(vm.readFile(path), "\n");
        for (uint256 i; i < lines.length; ++i) {
            if (bytes(lines[i]).length == 0) continue;
            string[] memory kv = vm.split(lines[i], " ");
            want[kv[0]] = vm.parseBytes(string.concat("0x", kv[1]));
        }
    }

    function _w(uint256 b) private pure returns (bytes32 w) {
        for (uint256 i; i < 32; ++i) {
            w |= bytes32(b << (8 * i));
        }
    }

    function test_theV12IdsAreTheOss() public view {
        bytes32 anchor = Ids.anchor(REGISTRY, WHO, _w(0x11), _w(0x22));
        bytes32 bounty = Ids.proofBounty(BOUNTIES, WHO, 3);
        assertEq(abi.encode(anchor), want["anchor_id"]);
        assertEq(abi.encode(bounty), want["proof_bounty_id"]);
        bytes32 c = Ids.proofCommit(bounty, _w(0x44), _w(0x55), _w(0x66));
        assertEq(abi.encode(c), want["proof_commit"]);
    }

    function test_theV12CallsAreTheOss() public view {
        bytes32 anchor = Ids.anchor(REGISTRY, WHO, _w(0x11), _w(0x22));
        bytes32 bounty = Ids.proofBounty(BOUNTIES, WHO, 3);
        bytes32 c = Ids.proofCommit(bounty, _w(0x44), _w(0x55), _w(0x66));
        (uint64 commitEnd, uint64 revealEnd) = (1_900_000_000, 1_900_172_800);
        assertEq(abi.encodeCall(INoxMachineBond.warm, (_w(0x44))), want["warm"]);
        assertEq(abi.encodeCall(INoxJury.appeal, (_w(0x77))), want["appeal"]);
        assertEq(abi.encodeCall(INoxJury.finalize, (_w(0x77))), want["finalize"]);
        assertEq(abi.encodeCall(INoxProofBounty.judge, (bounty)), want["judge"]);
        address to = 0x8888888888888888888888888888888888888888;
        assertEq(abi.encodeCall(INoxJury.withdrawCredit, (to)), want["withdraw_credit"]);
        bytes memory post =
            abi.encodeCall(INoxProofBounty.post, (_w(0x99), 400 ether, commitEnd, revealEnd));
        assertEq(post, want["post"]);
        bytes memory postSealed =
            abi.encodeCall(INoxProofBounty.postSealed, (_w(0x99), 400 ether, commitEnd, revealEnd));
        assertEq(postSealed, want["post_sealed"]);
        assertEq(abi.encodeCall(INoxProofBounty.commit, (bounty, _w(0x44), c)), want["commit"]);
        bytes memory reveal =
            abi.encodeCall(INoxProofBounty.reveal, (bounty, _w(0x44), _w(0x55), _w(0x66)));
        assertEq(reveal, want["reveal"]);
        bytes memory publish =
            abi.encodeCall(INoxReleaseRegistry.publish, (_w(0x11), _w(0x22), _w(0x33)));
        assertEq(publish, want["publish"]);
        bytes memory attest =
            abi.encodeCall(INoxReleaseRegistry.attest, (anchor, _w(0x44), _w(0x33)));
        assertEq(attest, want["attest"]);
        assertEq(
            abi.encodeCall(INoxReleaseRegistry.challenge, (anchor, _w(0x34))), want["challenge"]
        );
        bytes memory lock = abi.encodeCall(INoxReleaseRegistry.releaseLock, (anchor, _w(0x44)));
        assertEq(lock, want["release_lock"]);
    }
}
