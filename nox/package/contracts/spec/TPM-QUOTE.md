# TPM quote registration

Status: DESIGNED. The bond contract that checks it is TO BUILD. This page
says what a machine proves when it registers, how the contract checks it,
what that check does not establish, and the external facts it relies on,
with sources.

## What registration proves

A registration says three things:
1. **This attestation key signed this quote.** An ECDSA P-256 signature by
   (akX, akY) over `sha256(quoteInfo)` verifies.
2. **The machine ran a published NØNOS release when it signed.** The quote
   PCR selection and digest equal those of a release the timelock published
   and has not revoked.
3. **The quote is fresh and meant for this registration.** Its `extraData`
   is `quoteNonce` (`abi/NOX_WORK_V1.md` §3). That value binds the chain, the
   bond contract, the machine id, the operator key and a block hash from the
   last 256 blocks.

**What it does not prove:** that the attestation key lives in a hardware TPM.
That link comes from the enrolment root (below). A quote alone can come from
a software TPM.

## Two forms of extraData

`register` and `reattest` take a quote whose `extraData` is `quoteNonce`
itself, as a TPM tool quoting the nonce directly produces.

A NØNOS kernel never quotes a raw challenge. `mk_attest_doc` folds it
first (`src/security/attest_doc/binding.rs`):

    qualifyingData = BLAKE3("nonos.attest.bind.v3" | challenge
                            | registryRoot | dmaVendor u8 | enforcing u8
                            | unconfinedGrants u32 BE | identityDevices u32 BE)

That way the quote also signs which capsules were running and how the
IOMMU confined device DMA. `registerBound` and `reattestBound` take that
quote, with the registry root and DMA posture the attest document
reports. They recompute the fold on chain:
- BLAKE3 is in `src/lib/Blake3.sol`, one chunk. It measured 153,183 gas
  for the 94 bytes (`forge test --match-test test_gasForTheBinding -vv`,
  forge 1.7.1, commit 0e9d04e30, an x86_64 container);
- the result must equal `extraData`.

The posture is emitted in `PostureAttested` for buyers and juries to read.
Version 1 does not judge it. Whether to require an enforcing IOMMU is a
governance question, recorded in THREAT-MODEL T2.

## Parsing `TPMS_ATTEST`

The contract reads the structure field by field. It refuses anything that
does not match exactly, including trailing bytes. All integers are
big-endian (TPM 2.0 Library, Part 2, *TPMS_ATTEST* and *TPMS_QUOTE_INFO*).

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `0xff544347` |
| type | 2 | `0x8018` (TPM_ST_ATTEST_QUOTE) |
| qualifiedSigner | 2 + n | skipped, n ≤ 68 |
| extraData | 2 + n | n = 32, equal to `quoteNonce`, or to its kernel fold above |
| clockInfo | 17 | `safe` (last byte) must be 1 |
| firmwareVersion | 8 | recorded in the event, not judged |
| pcrSelect | 4 + Σ(3 + s) | count ≤ 4, each s ≤ 8; `sha256` of these bytes = release `pcrSelectHash` |
| pcrDigest | 2 + 32 | equal to release `pcrDigest` |

`clockInfo.safe = 1` refuses a quote whose clock may have rolled back.

## Signature check

The signature is checked by `staticcall` to `0x0000…0100` with the 160 bytes
`sha256(quoteInfo) ‖ r ‖ s ‖ akX ‖ akY`. A 32-byte word equal to 1 means the
signature verifies. Empty output means it does not.

The precompile accepts both s and n − s. A malleated signature gains an
attacker nothing: uniqueness is keyed on the EK hash, never on the
signature.

**Finding: P256VERIFY is live on Ethereum mainnet.** EXISTS.
- EIP-7951 places P256VERIFY at `0x100` with a cost of 6900 gas. It keeps
  RIP-7212 160-byte input and 32-byte output.
  Source: https://eips.ethereum.org/EIPS/eip-7951
- The precompile shipped in the Fusaka upgrade, which activated on mainnet
  at epoch 411392 on 2025-12-03.
  Source: https://blog.ethereum.org/2025/11/06/fusaka-mainnet-announcement
- Checked directly on 2026-12-03 against mainnet block 26,550,779:
  - an `eth_call` with a freshly generated valid P-256 vector returned
    `0x…01`;
  - the same vector with one byte changed returned empty output;
  - `eth_estimateGas` for the call was 30,811.
  The fork suite repeats both cases against forked mainnet state.

## TPM vendor support for ECC attestation keys

**Finding, partly confirmed.** The TCG EK Credential Profile defines
NIST P-256 EK templates, so P-256 is a standard curve for TPM 2.0 keys.
Source: https://trustedcomputinggroup.org/wp-content/uploads/TCG-EK-Credential-Profile-for-TPM-Family-2.0-Level-0-Version-2.6-Revision-23_16July24.pdf

**Not yet confirmed from a primary source.** Whether the PC Client Platform
TPM Profile makes `TPM_ECC_NIST_P256` with ECDSA *mandatory*, as opposed to
common, still needs a quote from the algorithm table of the published PTP.
Source to read: https://trustedcomputinggroup.org/resource/pc-client-platform-tpm

**Per-vendor confirmation, TO DO.** Each of the following must be confirmed
from its datasheet or certification report, recorded here, and backed by one
real quote per vendor in `test/fixtures/quotes/`:
- Infineon SLB 9670/9672;
- STMicro ST33;
- Nuvoton NPCT75x;
- Intel PTT;
- AMD fTPM.

EXISTS: the attestation of the NØNOS kernel key is already an ECC NIST P-256
ECDSA/SHA-256 signing key:
- `src/security/tpm/ak/template.rs` builds it with `TPM_ALG_ECC`,
  `TPM_ECC_NIST_P256`;
- `src/security/tpm/ak/public.rs` refuses any other public area.

A machine that registers therefore signs with the curve the precompile
checks. An RSA attestation key cannot register.

## The enrolment root

`enrolLeaf = keccak256(keccak256(abi.encode(ENROL_TAG, ekHash, akX, akY)))`
must sit, by OZ sorted-pair proof, under a root the timelock has accepted.

A root is the output of a registrar, as designed in
`docs/proposals/nox-marketplace-seller-enrollment.md`. For each leaf, the
registrar checks:
- the EK certificate chain to a manufacturer root;
- MakeCredential/ActivateCredential, which shows the AK is in the same TPM
  as the EK.

It then publishes the full transcript, so anyone can recompute the root and
re-check every chain.

`machineId` is derived from `ekHash`, so one TPM gives one machine. A second
AK from the same TPM maps to the same machine id and is refused. A slashed
EK can never register again.

**Trust that remains:** a registrar that admits a software TPM is caught
only by someone who audits its transcript. In version 1, accepting a root
is a timelock action. Bonded registrars that can be slashed are DESIGNED,
not built.

## Re-attestation

When its release is revoked, or it updates, a machine calls `reattest` with
a new quote under the same AK. Each attestation is numbered from 0, and
`attestedRelease(machineId, n)` stays readable forever. That is what lets a
Statement `release` be checked against what attestation `n` proved
(Contradiction).

While its current release is revoked, a machine is inactive:
- it cannot list, claim or sit on a jury;
- its bond stays slashable.
