# Registration quotes and releases

How NoxMachineBond checks the TPM quote a machine registers or
re-attests with (`bond/BondQuote.sol`, `lib/QuoteParser.sol`,
`lib/P256.sol`, `lib/Blake3.sol`), and what a release is on chain.

## What a registration establishes

1. The attestation key `(akX, akY)` signed the quote: an ECDSA P-256
   signature over `sha256(quoteInfo)` verifies.
2. When it signed, the PCRs of the machine matched a release the timelock
   published and that is not revoked.
3. The quote was made for this registration: its `extraData` binds the
   chain, the bond contract, the machine id, the operator and a block hash
   from the last 256 blocks.

It does not establish that the attestation key is in a hardware TPM. That
link rests on the enrolment root (below); a software TPM can produce a
valid quote.

## extraData

`quoteNonce = sha256(abi.encode(QUOTE_TAG, chainid, bond, machineId,
operator, refBlock, blockhash(refBlock)))` (`lib/Ids.sol`).

- `register` and `reattest` expect `extraData == quoteNonce`, as a TPM tool
  quoting the nonce directly produces.
- `registerBound` and `reattestBound` expect the value a NØNOS kernel puts
  in `qualifyingData` (`src/security/attest_doc/binding.rs`):

      BLAKE3("nonos.attest.bind.v3" | quoteNonce | registryRoot
             | dmaVendor u8 | dmaEnforcing u8
             | unconfinedGrants u32 BE | identityDevices u32 BE)

  The 94 bytes are hashed on chain by `lib/Blake3.sol` (one chunk, at most
  1024 bytes), measured at 153,183 gas by
  `forge test --match-test test_gasForTheBinding -vv`. The posture is
  emitted in `PostureAttested` and not judged.

## Parsing TPMS_ATTEST

`QuoteParser.parse` reads the structure field by field, big-endian (TPM 2.0
Library, Part 2), and refuses any other layout, any length out of bounds
and any trailing byte with `QuoteMalformed(offset)`.

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `0xff544347` |
| type | 2 | `0x8018` (TPM_ST_ATTEST_QUOTE) |
| qualifiedSigner | 2 + n | skipped, n at most 68 |
| extraData | 2 + 32 | returned |
| clockInfo | 17 | last byte (`safe`) must be 1 |
| firmwareVersion | 8 | skipped |
| pcrSelect | 4 + sum of (3 + s) | 1 to 4 banks, each s at most 8; its `sha256` is returned as `pcrSelectHash` |
| pcrDigest | 2 + 32 | returned; the quote must end here |

## Signature

`P256.verify` makes a `staticcall` to the P256VERIFY precompile at `0x100`
(EIP-7951) with `digest | r | s | x | y`. One 32-byte word equal to 1
means valid; anything else, including empty output, is refused
(`BadQuoteSignature`). On a chain without the precompile every quote is
refused (`test_attack_withoutThePrecompileEveryQuoteIsRefused`, run with
`evm_version` prague). The precompile accepts both `s` and `n - s`; machine
identity is keyed on the EK hash, not on the signature.

## Enrolment root

`enrolLeaf = keccak256(keccak256(abi.encode(ENROL_TAG, ekHash, akX, akY)))`
must prove, by OpenZeppelin `MerkleProof` (sorted pairs), to a root the
timelock accepted with `setEnrolRoot`. The contract does not check how a
root was built; checking EK certificate chains and that the AK lives in the
same TPM as the EK is the job of whoever builds the root, off chain.

`machineId` derives from `ekHash`, so one EK is one machine. A second AK
for the same EK maps to the same id and is refused, and an EK whose
machine was closed or slashed never registers again.

## Releases

    release = keccak256(abi.encode(IMAGE_TAG, pcrSelectHash, pcrDigest))

`pcrSelectHash` is the `sha256` of the quote `TPML_PCR_SELECTION` bytes
and `pcrDigest` the quote digest of those PCRs. A release therefore names
one measured image under one firmware and secure-boot configuration.

- `publishRelease(pcrSelectHash, pcrDigest, sourceHash)`: timelock only.
  `sourceHash` is emitted in `ReleasePublished` and not interpreted.
- `revokeRelease(release)`: timelock or guardian. Machines on a revoked
  release become ineligible at once: they cannot list, claim, attest or be
  drawn. They keep their bonds, stay slashable, can exit, and can
  `reattest` onto a live release. Revocation moves no funds, and
  publishing the same release again restores it.

`attestedRelease(machineId, n)` keeps every attestation a machine made.
A Statement is checked against the attestation it names
(`proveContradiction`), so revoking a release later does not turn an honest
earlier Statement into a contradiction.

## External facts

- P256VERIFY is part of Ethereum mainnet since the Fusaka upgrade
  (EIP-7951, https://eips.ethereum.org/EIPS/eip-7951).
- The attestation of the NØNOS kernel key is an ECC NIST P-256 ECDSA key
  (`src/security/tpm/ak/template.rs`; `src/security/tpm/ak/public.rs`
  refuses any other public area). An RSA attestation key cannot register.
- No quote from a hardware TPM vendor is in `test/`; the tests build quotes
  with `test/helpers/QuoteBuilder.sol`.
