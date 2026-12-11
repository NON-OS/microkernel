// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice BLAKE3 of one chunk (at most 1024 bytes), hashed as the root: what
/// the NØNOS kernel uses to fold a challenge, its capsule registry root and
/// its DMA posture into a TPM quote's qualifyingData
/// (src/security/attest_doc/binding.rs). Pure Solidity, no assembly; words
/// are kept one per uint256 and masked to 32 bits.
library Blake3 {
    uint256 internal constant MASK = 0xffffffff;
    uint256 internal constant CHUNK_START = 1;
    uint256 internal constant CHUNK_END = 2;
    uint256 internal constant ROOT = 8;
    uint256 internal constant MAX_INPUT = 1024;

    /// The message word each round reads at each position: the identity
    /// permuted by BLAKE3's MSG_PERMUTATION once per round.
    bytes internal constant SCHEDULE =
        hex"000102030405060708090a0b0c0d0e0f0206030a0700040d010b0c05090e0f0803040a0c0d02070e060509000b0f08010a070c090e030d0f04000b02050801060c0d090b0f0a0e080702050300010604090e0b05080c0f010d03000a020604070b0f0500010908060e0a020c0304070d";

    error InputTooLong(uint256 length);

    function hash(bytes memory input) internal pure returns (bytes32) {
        if (input.length > MAX_INPUT) revert InputTooLong(input.length);
        uint256[8] memory cv = _iv8();
        uint256 blocks = input.length == 0 ? 1 : (input.length + 63) / 64;
        uint256[16] memory out;
        for (uint256 b; b < blocks; ++b) {
            uint256 len = input.length - b * 64 > 64 ? 64 : input.length - b * 64;
            uint256 flags = (b == 0 ? CHUNK_START : 0) | (b == blocks - 1 ? CHUNK_END | ROOT : 0);
            out = _compress(cv, _words(input, b * 64, len), len, flags);
            for (uint256 i; i < 8; ++i) {
                cv[i] = out[i];
            }
        }
        return _bytes(cv);
    }

    function _iv8() private pure returns (uint256[8] memory iv) {
        iv = [
            uint256(0x6a09e667),
            0xbb67ae85,
            0x3c6ef372,
            0xa54ff53a,
            0x510e527f,
            0x9b05688c,
            0x1f83d9ab,
            0x5be0cd19
        ];
    }

    /// Sixteen little-endian message words from `len` bytes at `at`,
    /// zero-padded.
    function _words(bytes memory input, uint256 at, uint256 len)
        private
        pure
        returns (uint256[16] memory m)
    {
        for (uint256 i; i < len; ++i) {
            m[i / 4] |= uint256(uint8(input[at + i])) << (8 * (i % 4));
        }
    }

    function _compress(uint256[8] memory cv, uint256[16] memory m, uint256 len, uint256 flags)
        private
        pure
        returns (uint256[16] memory s)
    {
        uint256[8] memory iv = _iv8();
        for (uint256 i; i < 8; ++i) {
            s[i] = cv[i];
        }
        (s[8], s[9], s[10], s[11]) = (iv[0], iv[1], iv[2], iv[3]);
        (s[12], s[13], s[14], s[15]) = (0, 0, len, flags);
        bytes memory schedule = SCHEDULE;
        for (uint256 r; r < 7; ++r) {
            uint256 o = r * 16;
            _g(s, 0, 4, 8, 12, m[uint8(schedule[o])], m[uint8(schedule[o + 1])]);
            _g(s, 1, 5, 9, 13, m[uint8(schedule[o + 2])], m[uint8(schedule[o + 3])]);
            _g(s, 2, 6, 10, 14, m[uint8(schedule[o + 4])], m[uint8(schedule[o + 5])]);
            _g(s, 3, 7, 11, 15, m[uint8(schedule[o + 6])], m[uint8(schedule[o + 7])]);
            _g(s, 0, 5, 10, 15, m[uint8(schedule[o + 8])], m[uint8(schedule[o + 9])]);
            _g(s, 1, 6, 11, 12, m[uint8(schedule[o + 10])], m[uint8(schedule[o + 11])]);
            _g(s, 2, 7, 8, 13, m[uint8(schedule[o + 12])], m[uint8(schedule[o + 13])]);
            _g(s, 3, 4, 9, 14, m[uint8(schedule[o + 14])], m[uint8(schedule[o + 15])]);
        }
        for (uint256 i; i < 8; ++i) {
            s[i] ^= s[i + 8];
        }
    }

    function _g(
        uint256[16] memory s,
        uint256 a,
        uint256 b,
        uint256 c,
        uint256 d,
        uint256 x,
        uint256 y
    ) private pure {
        unchecked {
            s[a] = (s[a] + s[b] + x) & MASK;
            s[d] = _rotr(s[d] ^ s[a], 16);
            s[c] = (s[c] + s[d]) & MASK;
            s[b] = _rotr(s[b] ^ s[c], 12);
            s[a] = (s[a] + s[b] + y) & MASK;
            s[d] = _rotr(s[d] ^ s[a], 8);
            s[c] = (s[c] + s[d]) & MASK;
            s[b] = _rotr(s[b] ^ s[c], 7);
        }
    }

    function _rotr(uint256 x, uint256 n) private pure returns (uint256) {
        return ((x >> n) | (x << (32 - n))) & MASK;
    }

    /// The chaining value as 32 bytes, each word little-endian.
    function _bytes(uint256[8] memory cv) private pure returns (bytes32 h) {
        for (uint256 i; i < 8; ++i) {
            for (uint256 j; j < 4; ++j) {
                h |= bytes32(((cv[i] >> (8 * j)) & 0xff) << (248 - 8 * (4 * i + j)));
            }
        }
    }
}
