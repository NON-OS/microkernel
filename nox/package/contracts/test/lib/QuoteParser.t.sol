// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {QuoteParser} from "../../src/lib/QuoteParser.sol";
import {QuoteBuilder} from "../helpers/QuoteBuilder.sol";

contract QuoteHarness {
    function parse(bytes calldata q) external pure returns (QuoteParser.Quote memory) {
        return QuoteParser.parse(q);
    }
}

contract QuoteParserTest is Test {
    QuoteHarness internal h = new QuoteHarness();
    bytes32 internal constant NONCE = keccak256("nonce");
    bytes32 internal constant DIGEST = keccak256("digest");

    function test_readsTheThreeJudgedFields() public view {
        QuoteParser.Quote memory q = h.parse(QuoteBuilder.standard(NONCE, DIGEST));
        assertEq(q.extraData, NONCE);
        assertEq(q.pcrDigest, DIGEST);
        assertEq(q.pcrSelectHash, sha256(QuoteBuilder.selection()));
    }

    function test_twoBanksHashTheWholeSelection() public view {
        bytes memory sel = hex"00000002000b03910200000c03000000";
        QuoteParser.Quote memory q = h.parse(QuoteBuilder.build(NONCE, sel, DIGEST));
        assertEq(q.pcrSelectHash, sha256(sel));
    }

    function test_refusesWrongMagic() public {
        bytes memory q = QuoteBuilder.standard(NONCE, DIGEST);
        q[0] = 0x00;
        _refused(q, 0);
    }

    function test_refusesACertifyNotAQuote() public {
        bytes memory q = QuoteBuilder.standard(NONCE, DIGEST);
        q[5] = 0x17;
        _refused(q, 0);
    }

    function test_refusesShortExtraData() public {
        bytes memory q = abi.encodePacked(
            uint32(0xff544347),
            uint16(0x8018),
            QuoteBuilder.signerName(),
            uint16(31),
            // forge-lint: disable-next-line(unsafe-typecast)
            bytes31(NONCE)
        );
        _refused(q, 42);
    }

    function test_refusesAnUnsafeClock() public {
        bytes memory q = QuoteBuilder.standard(NONCE, DIGEST);
        q[42 + 34 + 16] = 0x00;
        _refused(q, 76);
    }

    function test_refusesEmptyAndOversizedSelections() public {
        _refused(QuoteBuilder.build(NONCE, hex"00000000", DIGEST), 101);
        _refused(QuoteBuilder.build(NONCE, hex"00000005", DIGEST), 101);
        _refused(QuoteBuilder.build(NONCE, hex"00000001000b09", DIGEST), 105);
    }

    function test_refusesTrailingBytes() public {
        bytes memory q = abi.encodePacked(QuoteBuilder.standard(NONCE, DIGEST), bytes1(0));
        _refused(q, q.length - 1);
    }

    function test_refusesEveryTruncation() public {
        bytes memory full = QuoteBuilder.standard(NONCE, DIGEST);
        for (uint256 n; n < full.length; ++n) {
            bytes memory cut = new bytes(n);
            for (uint256 i; i < n; ++i) {
                cut[i] = full[i];
            }
            vm.expectPartialRevert(QuoteParser.QuoteMalformed.selector);
            h.parse(cut);
        }
    }

    function testFuzz_neverAcceptsAFlippedHeaderByte(uint8 at, uint8 xor) public {
        vm.assume(xor != 0);
        bytes memory q = QuoteBuilder.standard(NONCE, DIGEST);
        uint256 i = bound(at, 0, 5);
        q[i] = bytes1(uint8(q[i]) ^ xor);
        vm.expectPartialRevert(QuoteParser.QuoteMalformed.selector);
        h.parse(q);
    }

    function _refused(bytes memory q, uint256 offset) private {
        vm.expectRevert(abi.encodeWithSelector(QuoteParser.QuoteMalformed.selector, offset));
        h.parse(q);
    }
}
