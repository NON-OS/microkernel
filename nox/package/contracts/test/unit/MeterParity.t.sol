// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {Vouchers} from "../../src/lib/Vouchers.sol";

contract VoucherHarness {
    function structHash(Vouchers.Voucher calldata v) external pure returns (bytes32) {
        return Vouchers.structHash(v);
    }
}

/// @notice The settlement hashes a voucher and derives a channel id exactly
/// as the meter does. userland/nonos_nox_meter/tests/work_parity.rs pins the
/// same two values for the same inputs with the meter's Rust code.
contract MeterParityTest is Test {
    function _fill(uint8 b) private pure returns (bytes32 w) {
        for (uint256 i; i < 32; ++i) {
            w |= bytes32(uint256(b) << (8 * i));
        }
    }

    function _addr(uint8 b) private pure returns (address) {
        return address(uint160(uint256(_fill(b))));
    }

    function test_theVoucherStructHashIsTheMeters() public {
        Vouchers.Voucher memory v = Vouchers.Voucher(
            _fill(1),
            _addr(0xaa),
            _addr(0xbb),
            _fill(2),
            _fill(3),
            0x0102030405060708090a0b0c0d0e0f10,
            7,
            1_900_000_000,
            _fill(4)
        );
        bytes32 got = new VoucherHarness().structHash(v);
        assertEq(got, 0x8acd5a0d3d91d0a4cef53f561d01c46cf8101d801355f25d7d2ecde7609c96b9);
    }

    function test_theChannelIdIsTheMeters() public {
        vm.chainId(1);
        bytes32 id = Ids.channel(_addr(0xcc), _addr(0xaa), _addr(0xbb), _fill(2), 5);
        assertEq(id, 0x61c4f656314d713a9db8e0c5c44edc4bfc08d10b8d69fb265d34c9b21d0dfdb8);
    }
}
