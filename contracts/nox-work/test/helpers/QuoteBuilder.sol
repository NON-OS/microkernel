// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice Builds TPMS_ATTEST quotes byte for byte as a TPM 2.0 emits them,
/// so the parser and registration are tested against the real layout.
library QuoteBuilder {
    /// PCR 0, 4 and 7 in byte 0 and PCR 9 in byte 1 of one SHA-256 bank,
    /// the selection AgentProof quotes.
    function selection() internal pure returns (bytes memory) {
        return hex"00000001000b03910200";
    }

    function signerName() internal pure returns (bytes memory) {
        return abi.encodePacked(uint16(34), uint16(0x000b), keccak256("ak name"));
    }

    function clockInfo(bool safe) internal pure returns (bytes memory) {
        return
            abi.encodePacked(
                uint64(123_456), uint32(7), uint32(3), safe ? bytes1(0x01) : bytes1(0x00)
            );
    }

    function build(bytes32 extraData, bytes memory pcrSelect, bytes32 pcrDigest)
        internal
        pure
        returns (bytes memory)
    {
        return abi.encodePacked(
            uint32(0xff544347),
            uint16(0x8018),
            signerName(),
            uint16(32),
            extraData,
            clockInfo(true),
            uint64(0x0001000200030004),
            pcrSelect,
            uint16(32),
            pcrDigest
        );
    }

    function standard(bytes32 extraData, bytes32 pcrDigest) internal pure returns (bytes memory) {
        return build(extraData, selection(), pcrDigest);
    }
}
