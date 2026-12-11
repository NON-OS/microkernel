// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {IWorkTypes} from "../../src/interfaces/IWorkTypes.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {Statements} from "../../src/lib/Statements.sol";

/// @notice The calls the OS builds, written out apart from the contracts:
/// their selectors must still be the deployed ones (settle_proto's kind
/// table pins those), so a wrong tuple here fails both ways.
interface IWorkCalls {
    function list(IWorkTypes.Listing calldata, Statements.Statement calldata, bytes calldata)
        external;
    function claimBounty(bytes32, Statements.Statement calldata, bytes calldata) external;
    function buy(bytes32, uint256) external;
    function buyEscrowed(bytes32, uint256) external;
    function register(
        INoxMachineBondTypes.Registration calldata,
        bytes calldata,
        bytes32,
        bytes32,
        bytes32[] calldata,
        uint256
    ) external;
    function registerBound(
        INoxMachineBondTypes.Registration calldata,
        INoxMachineBondTypes.Posture calldata,
        bytes calldata,
        bytes32,
        bytes32,
        bytes32[] calldata,
        uint256
    ) external;
}

/// @notice The contracts' own ids and abi.encodeCall against what the OS
/// builds for the same inputs (userland/nonos_nox_work/tests/parity.rs),
/// line by line through the fixture both sides read.
contract WorkParityTest is Test {
    address internal constant BOND = 0x5f5f5f5f5f5F5f5F5F5F5F5f5F5f5f5F5F5F5F5f;
    address internal constant SETTLEMENT = 0xe7e7e7E7E7e7e7e7E7E7e7e7E7e7e7E7e7E7E7e7;
    mapping(string => bytes) internal want;

    function setUp() public {
        vm.chainId(31_337);
        string memory path = "../../../userland/nonos_nox_work/tests/fixtures/work_calls.txt";
        string[] memory lines = vm.split(vm.readFile(path), "\n");
        for (uint256 i; i < lines.length; ++i) {
            if (bytes(lines[i]).length == 0) continue;
            string[] memory kv = vm.split(lines[i], " ");
            want[kv[0]] = vm.parseBytes(string.concat("0x", kv[1]));
        }
    }

    function _w(uint8 b) private pure returns (bytes32 w) {
        for (uint256 i; i < 32; ++i) {
            w |= bytes32(uint256(b) << (8 * i));
        }
    }

    function _a(uint8 b) private pure returns (address) {
        return address(uint160(uint256(_w(b))));
    }

    function _listing() private pure returns (IWorkTypes.Listing memory) {
        return IWorkTypes.Listing(
            2, 1, keccak256("install"), 25 ether, _a(0xbb), _w(0x11), _w(0x22), 100 ether, _w(0x33)
        );
    }

    function _registration() private pure returns (INoxMachineBondTypes.Registration memory) {
        return INoxMachineBondTypes.Registration(
            _w(0x77), _w(0x88), _w(0x99), _a(0xaa), _a(0xbb), _w(0x55), 26_550_770
        );
    }

    function _statement(uint8 kind, bytes32 subject, bytes32 body)
        private
        pure
        returns (Statements.Statement memory)
    {
        return Statements.Statement(Ids.machine(_w(0x77)), kind, subject, 0, body, _w(0x55), 0);
    }

    function test_idsAreTheOss() public view {
        bytes32 machine = Ids.machine(_w(0x77));
        assertEq(abi.encode(machine), want["machine_id"]);
        assertEq(abi.encode(Ids.enrolLeaf(_w(0x77), _w(0x88), _w(0x99))), want["enrol_leaf"]);
        bytes32 nonce = Ids.quoteNonce(BOND, machine, _a(0xaa), 26_550_770, _w(0xee));
        assertEq(abi.encode(nonce), want["quote_nonce"]);
        assertEq(abi.encode(keccak256(abi.encode(_listing()))), want["listing_body"]);
        bytes32 id = Ids.listing(SETTLEMENT, machine, _w(0x11), _w(0x33));
        assertEq(abi.encode(id), want["listing_id"]);
    }

    function test_callsAreTheOss() public view {
        bytes memory sig = abi.encodePacked(_w(0x66), _w(0x66), bytes1(0x1b));
        bytes32 id = Ids.listing(SETTLEMENT, Ids.machine(_w(0x77)), _w(0x11), _w(0x33));
        bytes32 body = keccak256(abi.encode(_listing()));
        bytes memory list = abi.encodeCall(
            IWorkCalls.list, (_listing(), _statement(Statements.LISTING, id, body), sig)
        );
        assertEq(list, want["list"]);
        bytes memory claim = abi.encodeCall(
            IWorkCalls.claimBounty,
            (_w(0x99), _statement(Statements.CLAIM, _w(0x99), _w(0x44)), sig)
        );
        assertEq(claim, want["claim_bounty"]);
        assertEq(abi.encodeCall(IWorkCalls.buy, (id, 25 ether)), want["buy"]);
        assertEq(abi.encodeCall(IWorkCalls.buyEscrowed, (id, 25 ether)), want["buy_escrowed"]);
        bytes32[] memory proof = new bytes32[](2);
        (proof[0], proof[1]) = (_w(0xab), _w(0xcd));
        bytes memory quote = new bytes(145);
        for (uint256 i; i < 145; ++i) {
            quote[i] = 0xc0;
        }
        bytes memory reg = abi.encodeCall(
            IWorkCalls.register, (_registration(), quote, _w(0x12), _w(0x34), proof, 1_000 ether)
        );
        assertEq(reg, want["register"]);
        INoxMachineBondTypes.Posture memory posture =
            INoxMachineBondTypes.Posture(_w(0x5a), 1, true, 0, 3);
        bytes memory bound = abi.encodeCall(
            IWorkCalls.registerBound,
            (_registration(), posture, quote, _w(0x12), _w(0x34), proof, 1_000 ether)
        );
        assertEq(bound, want["register_bound"]);
        assertEq(IWorkCalls.registerBound.selector, bytes4(0x27ca3f77), "the bond's own selector");
    }
}
