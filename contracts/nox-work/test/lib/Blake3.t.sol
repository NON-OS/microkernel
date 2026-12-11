// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {Blake3} from "../../src/lib/Blake3.sol";

contract Blake3Harness {
    function hash(bytes memory input) external pure returns (bytes32) {
        return Blake3.hash(input);
    }
}

/// @notice BLAKE3 against the reference implementation (the blake3 Python
/// package) over the official test-vector input, byte i = i mod 251, at
/// every block and chunk boundary; and the kernel's quote binding.
contract Blake3Test is Test {
    Blake3Harness internal h = new Blake3Harness();

    function _input(uint256 n) private pure returns (bytes memory b) {
        b = new bytes(n);
        for (uint256 i; i < n; ++i) {
            // forge-lint: disable-next-line(unsafe-typecast)
            b[i] = bytes1(uint8(i % 251));
        }
    }

    function test_theReferenceVectors() public view {
        uint256[13] memory n = [uint256(0), 1, 2, 3, 63, 64, 65, 127, 128, 129, 512, 1023, 1024];
        bytes32[13] memory want = [
            bytes32(0xaf1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262),
            0x2d3adedff11b61f14c886e35afa036736dcd87a74d27b5c1510225d0f592e213,
            0x7b7015bb92cf0b318037702a6cdd81dee41224f734684c2c122cd6359cb1ee63,
            0xe1be4d7a8ab5560aa4199eea339849ba8e293d55ca0a81006726d184519e647f,
            0xe9bc37a594daad83be9470df7f7b3798297c3d834ce80ba85d6e207627b7db7b,
            0x4eed7141ea4a5cd4b788606bd23f46e212af9cacebacdc7d1f4c6dc7f2511b98,
            0xde1e5fa0be70df6d2be8fffd0e99ceaa8eb6e8c93a63f2d8d1c30ecb6b263dee,
            0xd81293fda863f008c09e92fc382a81f5a0b4a1251cba1634016a0f86a6bd640d,
            0xf17e570564b26578c33bb7f44643f539624b05df1a76c81f30acd548c44b45ef,
            0x683aaae9f3c5ba37eaaf072aed0f9e30bac0865137bae68b1fde4ca2aebdcb12,
            0x87aa0321ee04decf72d6fe8d5799d6216db538c0da4a367d6d456643e9ea7994,
            0x10108970eeda3eb932baac1428c7a2163b0e924c9a9e25b35bba72b28f70bd11,
            0x42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7
        ];
        for (uint256 i; i < n.length; ++i) {
            assertEq(h.hash(_input(n[i])), want[i]);
        }
    }

    /// The 94 bytes binding.rs hashes for challenge 0xab.., registry root
    /// 0xcd.., an enforcing IOMMU of vendor 1, 0 unconfined grants and 3
    /// identity-mapped devices.
    function test_theKernelsQuoteBinding() public view {
        bytes memory b = abi.encodePacked(
            "nonos.attest.bind.v3",
            bytes32(type(uint256).max / 255 * 0xab),
            bytes32(type(uint256).max / 255 * 0xcd),
            uint8(1),
            uint8(1),
            uint32(0),
            uint32(3)
        );
        assertEq(b.length, 94);
        assertEq(h.hash(b), 0x4dd21b39dfabbf76494515672a151b4c11be3c730bc6f9af94f4951451e19a79);
    }

    function test_refusesMoreThanOneChunk() public {
        vm.expectRevert(abi.encodeWithSelector(Blake3.InputTooLong.selector, 1025));
        h.hash(new bytes(1025));
    }

    function test_gasForTheBinding() public {
        uint256 before = gasleft();
        h.hash(new bytes(94));
        emit log_named_uint("gas for a 94-byte hash", before - gasleft());
    }
}
