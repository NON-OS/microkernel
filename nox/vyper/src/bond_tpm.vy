# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title A TPM 2.0 quote, read and checked
@notice Reads a TPMS_ATTEST quote (TPM 2.0 Library, Part 2) as the
        the QuoteParser of the reference does, refusing with "quote" any other
        layout, any length out of bounds and any trailing byte. It checks
        the quote extraData against the challenge, its PCR selection and
        digest against the image of a release id, and its P-256 signature by the
        the attestation of the machine key through the P256VERIFY precompile
        (EIP-7951, address 0x100), refusing with "quote signature".
        Whether the release is accepted is the registry to say.
"""

TPM_GENERATED: constant(uint256) = 4283712327  # 0xff544347
ST_ATTEST_QUOTE: constant(uint256) = 32792  # 0x8018
MAX_QUOTE: constant(uint256) = 256
MAX_SIGNER: constant(uint256) = 68
MAX_BANKS: constant(uint256) = 4
MAX_SELECT: constant(uint256) = 8
CLOCK_INFO: constant(uint256) = 17
FIRMWARE: constant(uint256) = 8
P256VERIFY: constant(address) = 0x0000000000000000000000000000000000000100
IMAGE_TAG: constant(bytes32) = keccak256("NONOS.nox.image.v1")


@internal
@pure
def _u(q: Bytes[MAX_QUOTE], o: uint256, n: uint256) -> uint256:
    """`n` bytes (1, 2 or 4) at `o`, big endian; refused past the end."""
    assert o + n <= len(q), "quote"
    if n == 1:
        return convert(slice(q, o, 1), uint256)
    if n == 2:
        return convert(slice(q, o, 2), uint256)
    return convert(slice(q, o, 4), uint256)


@internal
@pure
def _b32(q: Bytes[MAX_QUOTE], o: uint256) -> bytes32:
    assert o + 32 <= len(q), "quote"
    return convert(slice(q, o, 32), bytes32)


@internal
@pure
def _parse(q: Bytes[MAX_QUOTE]) -> (bytes32, bytes32, bytes32):
    """The extraData of the quote, the SHA-256 of its PCR selection, and its PCR
    digest."""
    assert self._u(q, 0, 4) == TPM_GENERATED and self._u(q, 4, 2) == ST_ATTEST_QUOTE, "quote"
    o: uint256 = 6
    signer: uint256 = self._u(q, o, 2)
    assert signer <= MAX_SIGNER, "quote"
    o += 2 + signer
    assert self._u(q, o, 2) == 32, "quote"
    extra: bytes32 = self._b32(q, o + 2)
    o += 34
    assert self._u(q, o + CLOCK_INFO - 1, 1) == 1, "quote"
    o += CLOCK_INFO + FIRMWARE
    start: uint256 = o
    banks: uint256 = self._u(q, o, 4)
    assert banks != 0 and banks <= MAX_BANKS, "quote"
    o += 4
    for _: uint256 in range(banks, bound=MAX_BANKS):
        size: uint256 = self._u(q, o + 2, 1)
        assert size <= MAX_SELECT and o + 3 + size <= len(q), "quote"
        o += 3 + size
    selection: bytes32 = sha256(slice(q, start, o - start))
    assert self._u(q, o, 2) == 32, "quote"
    digest: bytes32 = self._b32(q, o + 2)
    assert o + 34 == len(q), "quote"
    return extra, selection, digest


@internal
@view
def _p256(digest: bytes32, r: bytes32, s: bytes32, x: bytes32, y: bytes32) -> bool:
    """The precompile answers one word equal to 1 for a valid signature and
    nothing for anything else, malformed input included."""
    ok: bool = False
    out: Bytes[32] = b""
    ok, out = raw_call(P256VERIFY, concat(digest, r, s, x, y), max_outsize=32,
                       is_static_call=True, revert_on_failure=False)
    return ok and len(out) == 32 and convert(out, uint256) == 1


@internal
@pure
def _image(selection: bytes32, digest: bytes32) -> bytes32:
    return keccak256(abi_encode(IMAGE_TAG, selection, digest))


@internal
@view
def _check(ak_x: bytes32, ak_y: bytes32, release: bytes32, challenge: bytes32,
           q: Bytes[MAX_QUOTE], r: bytes32, s: bytes32):
    extra: bytes32 = empty(bytes32)
    selection: bytes32 = empty(bytes32)
    digest: bytes32 = empty(bytes32)
    extra, selection, digest = self._parse(q)
    assert extra == challenge and self._image(selection, digest) == release, "quote"
    assert self._p256(sha256(q), r, s, ak_x, ak_y), "quote signature"
