// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {INoxProofBounty} from "../../src/interfaces/INoxProofBounty.sol";
import {Ids} from "../../src/lib/Ids.sol";

/// @notice The sealed-tests calls and the Sealed log the OS builds and reads
/// (userland/nonos_nox_work/tests/sealed.rs), held to abi.encodeCall and to
/// the event's own selector and encoding through the fixture both sides
/// read, so the poster's seal and a juror's reading cannot drift from the
/// contract.
contract SealParityTest is Test {
    mapping(string => bytes) internal want;

    function setUp() public {
        string memory path = "../../../userland/nonos_nox_work/tests/fixtures/sealed_calls.txt";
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

    function _wraps() private pure returns (bytes[5] memory wraps) {
        for (uint256 i; i < 5; ++i) {
            if (i == 3) continue;
            wraps[i] = new bytes(80);
            for (uint256 j; j < 80; ++j) {
                // forge-lint: disable-next-line(unsafe-typecast)
                wraps[i][j] = bytes1(uint8(0xc0 + i));
            }
        }
    }

    function test_theSealCallsAreTheOss() public view {
        bytes memory key = abi.encodeCall(INoxProofBounty.setSealKey, (_w(0xa0), _w(0xb0)));
        assertEq(key, want["set_seal_key"]);
        bytes memory seal = abi.encodeCall(INoxProofBounty.seal, (_w(0x99), _w(0x77), _wraps()));
        assertEq(seal, want["seal"]);
    }

    function test_theSealedLogIsWhatTheOsReads() public view {
        assertEq(abi.encode(INoxProofBounty.Sealed.selector), want["sealed_topic"]);
        bytes32[5] memory jurors;
        bytes32[5] memory keys;
        for (uint256 i; i < 5; ++i) {
            jurors[i] = _w(0xa0 + i);
            keys[i] = i == 3 ? bytes32(0) : _w(0xb0 + i);
        }
        assertEq(abi.encode(jurors, keys, _wraps()), want["sealed_data"]);
    }

    function test_theVaultCommitmentIsTheOss() public view {
        assertEq(abi.encode(Ids.vault(_w(0x99), _w(0x55), _w(0x66))), want["vault_commit"]);
    }
}
