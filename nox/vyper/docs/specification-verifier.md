# Proof verification

This page specifies `NoxV4Openings`, `NoxV4Verifier` and `NoxQuoteCheck`. The rules common to every
contract, and the deployment order, are in
[`specification.md`](specification.md).

## NoxV4Openings

Purpose: the Merkle openings and radix-8 FRI folds of a `nox_verify` v4
attestation proof that `NoxV4Verifier` has decoded. No state.

| Function | Effect |
|---|---|
| `check(proof, L, old_base, folds, positions) -> bool` (view) | Rebases the layout `L` to the calldata of this call, checks every opened value under its root (`v4_trees.vy`, `v4_merkle.vy`) and every fold to the final polynomial (`v4_fri.vy`). Returns True or reverts. |

Reverts: `"shape"` (widths or counts other than those of the statement),
`"merkle"`, `"fri"`. Constant: `PERIODIC_ROOT`.

## NoxV4Verifier

Purpose: verifies a format-7 proof of the v4 attestation statement as
`nox_verify::verify` does (NON-OS/STARKs at commit a41bb8bb0dac). No state.

| Function | Effect |
|---|---|
| `verify(proof, words, program) -> bool` (view) | Checks the 40-byte header, the nine public words, the decoding, the transcript and its grinds, the composition at z from the program image, and the DEEP check, then calls `NoxV4Openings.check`. Returns True or reverts. |
| `openings()`, `PROVABLE_BITS()`, `FUNDS_THRESHOLD_BITS()`, `RELEASES_FUNDS()` (view) | The paired openings contract and the constants below. |

Reverts: `"length"` (proof under 40 bytes or over 131,072, image not
3,780 bytes), `"header"`, `"publics"`, `"encoding"`, `"shape"`,
`"grind"`, `"draw"`, `"program"` (image keccak256 other than
`PROGRAM_HASH`), `"compose"`, `"deep"`, `"openings"`, and the openings
the reasons of the contract.

| Constant | Value |
|---|---|
| `PROVABLE_BITS` | 78 |
| `FUNDS_THRESHOLD_BITS` | 100 |
| `RELEASES_FUNDS` | `PROVABLE_BITS >= FUNDS_THRESHOLD_BITS`, so False |
| field | Goldilocks, p = 2^64 - 2^32 + 1 |
| queries, FRI layers, final polynomial | 26, 3 (radix 8), 256 coefficients |

The values are read from the source: `grep -nE
"PROVABLE_BITS|FUNDS_THRESHOLD|N_Q|N_LAYERS|N_FINAL" src/NoxV4Verifier.vy
src/v4_transcript.vy`. No contract in the set calls the verifier, and no
funds move on its answer.

## NoxQuoteCheck

Purpose: the TPM quote check the machine bond calls. No state; the bond
accepts only the contract whose runtime code hashes to
`QUOTE_CHECK_CODEHASH`.

| Function | Effect |
|---|---|
| `check(akX, akY, release, challenge, posture, quote, sigR, sigS) -> bool` (view) | Requires a confined DMA posture; folds the challenge and posture into the qualifying data with BLAKE3; parses the quote; requires its extraData to equal that value and its PCR selection and digest to hash to the image id `release`; verifies the P-256 signature over SHA-256 of the quote through P256VERIFY (EIP-7951, address `0x100`). Returns True or reverts. |

The posture is confined when `dmaVendor` is 1 to 4 (VT-d, AMD-Vi, SMMUv3,
DART), `dmaEnforcing` is true, and `unconfinedGrants` and
`identityDevices` are zero. The qualifying data is BLAKE3 of
`"nonos.attest.bind.v4" || challenge || registryRoot || releaseSet ||
dmaVendor (1 byte) || dmaEnforcing (1 byte) || unconfinedGrants (4 bytes,
big endian) || identityDevices (4 bytes, big endian)`, the layout of the
kernel `src/security/attest_doc/binding.rs`. The image id is
`keccak256(abi_encode(keccak256("NONOS.nox.image.v1"), sha256(PCR
selection), PCR digest))`.

Reverts: `"dma not confined"`, `"quote"` (layout, length, extraData or
image), `"quote signature"`, `"too long"` (BLAKE3 input over 1,024
bytes). On a chain without P256VERIFY every quote is refused.
