// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice Reads a TPM 2.0 TPMS_ATTEST quote (TPM 2.0 Library, Part 2) and
/// returns the three fields registration judges. Any other layout, any
/// length out of bounds and any trailing byte is refused.
library QuoteParser {
    uint32 internal constant TPM_GENERATED = 0xff544347;
    uint16 internal constant ST_ATTEST_QUOTE = 0x8018;
    uint256 internal constant MAX_SIGNER = 68;
    uint256 internal constant MAX_BANKS = 4;
    uint256 internal constant MAX_SELECT = 8;
    uint256 internal constant CLOCK_INFO = 17;
    uint256 internal constant FIRMWARE = 8;

    struct Quote {
        bytes32 extraData;
        bytes32 pcrSelectHash;
        bytes32 pcrDigest;
    }

    error QuoteMalformed(uint256 offset);

    function parse(bytes calldata q) internal pure returns (Quote memory out) {
        if (_u32(q, 0) != TPM_GENERATED || _u16(q, 4) != ST_ATTEST_QUOTE) revert QuoteMalformed(0);
        uint256 o = 6;
        uint256 signer = _u16(q, o);
        if (signer > MAX_SIGNER) revert QuoteMalformed(o);
        o += 2 + signer;
        if (_u16(q, o) != 32) revert QuoteMalformed(o);
        out.extraData = _b32(q, o + 2);
        o += 34;
        _need(q, o, CLOCK_INFO);
        if (uint8(q[o + CLOCK_INFO - 1]) != 1) revert QuoteMalformed(o);
        o += CLOCK_INFO + FIRMWARE;
        uint256 start = o;
        o = _skipSelection(q, o);
        out.pcrSelectHash = sha256(q[start:o]);
        if (_u16(q, o) != 32) revert QuoteMalformed(o);
        out.pcrDigest = _b32(q, o + 2);
        if (o + 34 != q.length) revert QuoteMalformed(o + 34);
    }

    function _skipSelection(bytes calldata q, uint256 o) private pure returns (uint256) {
        uint256 banks = _u32(q, o);
        if (banks == 0 || banks > MAX_BANKS) revert QuoteMalformed(o);
        o += 4;
        for (uint256 i; i < banks; ++i) {
            _need(q, o, 3);
            uint256 size = uint8(q[o + 2]);
            if (size > MAX_SELECT) revert QuoteMalformed(o);
            _need(q, o, 3 + size);
            o += 3 + size;
        }
        return o;
    }

    function _need(bytes calldata q, uint256 o, uint256 n) private pure {
        if (o + n > q.length) revert QuoteMalformed(o);
    }

    function _u16(bytes calldata q, uint256 o) private pure returns (uint256) {
        _need(q, o, 2);
        return uint16(bytes2(q[o:o + 2]));
    }

    function _u32(bytes calldata q, uint256 o) private pure returns (uint256) {
        _need(q, o, 4);
        return uint32(bytes4(q[o:o + 4]));
    }

    function _b32(bytes calldata q, uint256 o) private pure returns (bytes32) {
        _need(q, o, 32);
        return bytes32(q[o:o + 32]);
    }
}
