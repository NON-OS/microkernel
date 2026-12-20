# NONOSATT version 6: layout and fields

This page gives the byte layout of a version 6 document, what each field means and which PCRs the quote covers.

## Layout

| Offset | Field | Size | Rule |
|---|---|---|---|
| 0 | `magic` | 8 | `NONOSATT` |
| 8 | `version` | `u32` | 6 |
| 12 | `challenge` | 32 | |
| 44 | `registry_root` | 32 | |
| 76 | `release_set` | 32 | |
| 108 | `capsule_count` | `u32` | |
| 112 | `registry_complete` | `u8` | 0 or 1 |
| 113 | `iommu_vendor` | `u8` | 0 to 4 |
| 114 | `iommu_enforcing` | `u8` | 0 or 1 |
| 115 | `unconfined_grants` | `u32` | |
| 119 | `identity_devices` | `u32` | |
| 123 | `pcr_count` | `u8` | 8 |
| 124 | PCR entries | 8 × 33 | each `index: u8`, `value: 32`; indices 0, 1, 2, 4, 7, 8, 9, 14 in that order |
| 388 | `log_len`, `log` | `u32` + 0 to 1 048 576 | the TCG event log |
| | `attest_len`, `attest` | `u32` + 1 to 1024 | `TPMS_ATTEST`, byte for byte as the TPM signed it |
| | `sig_len`, `signature` | `u32` + 1 to 72 | `TPMT_SIGNATURE`, whole |
| | `ak_len`, `ak_public` | `u32` + 64 | the uncompressed P-256 point of the AK, x then y; `ak_len` is exactly 64 |

- Nothing may follow `ak_public`.
- The whole document is at most 1 114 112 bytes (1 MiB of log and 64 KiB
  for the rest).
- A reader judges each length against its cap before it takes the bytes.
- The minimum for `attest` and `signature`, the maximum of each, the fixed
  `ak_len` and the document cap belong to the reader (`nsh_attest`); the
  encoder of the kernel writes the length of each field as it is.

Implemented in: `src/security/attest_doc/document_encode.rs`, `userland/nsh_attest/src/doc/parse.rs`, `userland/nsh_attest/src/consts.rs`.

## Field meanings

| Field | Meaning | Bound by the quote |
|---|---|---|
| `challenge` | The 32 bytes the requester asked the document to carry. In nsh/1, the attestation challenge. | yes, through `extraData` |
| `registry_root` | The root of the registry over every capsule that passed the spawn gate and has not exited. | yes, through `extraData` |
| `release_set` | What runs, by its measurements alone: the same value for the same set of capsule images, whatever their pids, caps, start order or how many copies run. | yes, through `extraData` |
| `capsule_count` | How many entries the registry holds. | no |
| `registry_complete` | 1 while every running capsule is in the registry. The kernel refuses to produce a document otherwise, so it always writes 1. | no |
| `iommu_vendor` | 0 none, 1 Intel VT-d, 2 AMD-Vi, 3 ARM SMMUv3, 4 Apple DART (one per DMA master, every stream translated, never in bypass; `docs/apple/dart.md`). Any other value is refused, never read as 0 or as another unit. | yes |
| `iommu_enforcing` | The IOMMU translates with this kernel tables. | yes |
| `unconfined_grants` | Device mappings no IOMMU domain confines. | yes |
| `identity_devices` | Devices found and not claimed that the IOMMU still lets reach all of memory. | yes |
| PCR values | Read just before the quote and matched against its digest. | yes, through `pcrDigest` |
| `log` | The firmware TCG event log as the loader carried it, with the kernel PCR 14 events after it. Empty when the loader carried none. | through the replay to the quoted PCRs |
| `attest`, `signature` | The quote. | |
| `ak_public` | The key `signature` verifies under. | |

Device DMA is confined only when an IOMMU is present and enforcing, and
both `unconfined_grants` and `identity_devices` are zero.

Implemented in: `src/security/attest_doc/document.rs`, `src/security/attest_doc/posture.rs`, `userland/nsh_attest/src/doc/mod.rs`.

## Quoted PCRs

| PCR | Extended by | How a client checks it |
|---|---|---|
| 0, 1, 2, 7 | firmware | Replay of the log; equal to the enrolment certificate. |
| 4 | firmware: boot manager and loader Authenticode digests | Replay of the log; applications held to the release loader and the enrolled boot applications. |
| 8 | the loader | Equal to the accepted release value. |
| 9 | the loader: the admitted kernel | Picks the accepted release. |
| 14 | the kernel: capsule events | Replay of the log; every capsule kind 1. |

The quote selects these eight in the SHA-256 bank: selection bitmap
`97 43 00`. `pcrDigest` is SHA-256 of the eight values in the order above.

Implemented in: `src/security/attest_doc/document_consts.rs`, `src/security/attest_doc/produce_judge.rs`, `userland/nsh_attest/src/quote/select.rs`.
