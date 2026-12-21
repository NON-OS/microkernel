# NONOSATT version 6: layout and fields

This page gives the byte layout of a version 6 document, what each field means and which PCRs the quote covers.

## Layout

The kernel writes the fields in this order
([`src/security/attest_doc/document_encode.rs:25`](../../src/security/attest_doc/document_encode.rs#L25 "encode")); `nsh_attest` reads them in the
same order ([`userland/nsh_attest/src/doc/parse.rs:43`](../../userland/nsh_attest/src/doc/parse.rs#L43 "body")).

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

- Nothing may follow `ak_public` ([`userland/nsh_attest/src/doc/parse.rs:70`](../../userland/nsh_attest/src/doc/parse.rs#L70 "finish")).
- The whole document is at most 1 114 112 bytes (1 MiB of log and 64 KiB
  for the rest, [`userland/nsh_attest/src/consts.rs:27`](../../userland/nsh_attest/src/consts.rs#L27 "MAX_DOC")).
- A reader judges each length against its cap before it takes the bytes
  ([`userland/nsh_attest/src/read_fields.rs:49`](../../userland/nsh_attest/src/read_fields.rs#L49 "sized")).
- The minimum for `attest` and `signature`, the maximum of each, the fixed
  `ak_len` and the document cap belong to the reader (`nsh_attest`,
  [`userland/nsh_attest/src/doc/parse.rs:67`](../../userland/nsh_attest/src/doc/parse.rs#L67 "MAX_ATTEST")); the
  encoder of the kernel writes the length of each field as it is
  ([`src/security/attest_doc/document_encode.rs:47`](../../src/security/attest_doc/document_encode.rs#L47 "attest")).

## Field meanings

| Field | Meaning | Bound by the quote |
|---|---|---|
| `challenge` | The 32 bytes the requester asked the document to carry. In nsh/1, the attestation challenge ([`userland/nsh_crypto/src/challenge.rs:23`](../../userland/nsh_crypto/src/challenge.rs#L23 "attest_challenge")). | yes, through `extraData` ([`src/security/attest_doc/binding.rs:68`](../../src/security/attest_doc/binding.rs#L68 "challenge")) |
| `registry_root` | The root of the registry over every capsule that passed the spawn gate and has not exited ([`src/security/attest_registry/entry.rs:19`](../../src/security/attest_registry/entry.rs#L19 "spawn")). | yes, through `extraData` |
| `release_set` | What runs, by its measurements alone: the same value for the same set of capsule images, whatever their pids, caps, start order or how many copies run ([`src/security/attest_registry/release_set.rs:28`](../../src/security/attest_registry/release_set.rs#L28 "release_set")). | yes, through `extraData` |
| `capsule_count` | How many entries the registry holds ([`src/security/attest_doc/produce.rs:70`](../../src/security/attest_doc/produce.rs#L70 "attested_count")). | no |
| `registry_complete` | 1 while every running capsule is in the registry ([`src/security/attest_doc/document.rs:39`](../../src/security/attest_doc/document.rs#L39 "registry_complete")). The kernel refuses to produce a document otherwise, so it always writes 1. | no |
| `iommu_vendor` | 0 none, 1 Intel VT-d, 2 AMD-Vi, 3 ARM SMMUv3, 4 Apple DART, one in front of each DMA master ([`src/security/attest_doc/document_consts.rs:30`](../../src/security/attest_doc/document_consts.rs#L30 "IOMMU_NONE")). Any other value is refused, never read as 0 or as another unit ([`userland/nsh_attest/src/doc/parse.rs:50`](../../userland/nsh_attest/src/doc/parse.rs#L50 "IOMMU_APPLE_DART")). | yes |
| `iommu_enforcing` | The IOMMU translates with the tables of this kernel ([`src/security/attest_doc/document.rs:43`](../../src/security/attest_doc/document.rs#L43 "iommu_enforcing")). | yes |
| `unconfined_grants` | Device mappings no IOMMU domain confines ([`src/security/attest_doc/document.rs:48`](../../src/security/attest_doc/document.rs#L48 "unconfined_grants")). | yes |
| `identity_devices` | Devices found and not claimed that the IOMMU still lets reach all of memory ([`src/security/attest_doc/document.rs:52`](../../src/security/attest_doc/document.rs#L52 "identity_devices")). | yes |
| PCR values | Read just before the quote and matched against its digest ([`src/security/attest_doc/document.rs:55`](../../src/security/attest_doc/document.rs#L55 "pcrs")). | yes, through `pcrDigest` |
| `log` | The firmware TCG event log as the loader carried it, with the kernel PCR 14 events after it. Empty when the loader carried none ([`src/security/attest_doc/document.rs:59`](../../src/security/attest_doc/document.rs#L59 "log")). | through the replay to the quoted PCRs |
| `attest`, `signature` | The quote ([`src/security/attest_doc/document.rs:61`](../../src/security/attest_doc/document.rs#L61 "attest")). | |
| `ak_public` | The key `signature` verifies under ([`src/security/attest_doc/document.rs:67`](../../src/security/attest_doc/document.rs#L67 "ak_public")). | |

Device DMA is confined only when an IOMMU is present and enforcing, and
both `unconfined_grants` and `identity_devices` are zero
([`userland/nsh_attest/src/steps/dma.rs:25`](../../userland/nsh_attest/src/steps/dma.rs#L25 "present")). The kernel reads the four values once
([`src/security/attest_doc/posture.rs:28`](../../src/security/attest_doc/posture.rs#L28 "dma_posture")).

## Quoted PCRs

| PCR | Extended by | How a client checks it |
|---|---|---|
| 0, 1, 2, 7 | firmware | Replay of the log; equal to the enrolment certificate ([`userland/nsh_attest/src/consts.rs:38`](../../userland/nsh_attest/src/consts.rs#L38 "ENROLLED_PCRS")). |
| 4 | firmware: boot manager and loader Authenticode digests | Replay of the log; applications held to the release loader and the enrolled boot applications. |
| 8 | the loader | Equal to the accepted release value ([`userland/nsh_attest/src/steps/release.rs:28`](../../userland/nsh_attest/src/steps/release.rs#L28 "pcr8")). |
| 9 | the loader: the admitted kernel | Picks the accepted release ([`userland/nsh_attest/src/steps/release.rs:27`](../../userland/nsh_attest/src/steps/release.rs#L27 "release")). |
| 14 | the kernel: capsule events | Replay of the log; every capsule kind 1. |

The list is [`src/security/attest_doc/document_consts.rs:41`](../../src/security/attest_doc/document_consts.rs#L41 "QUOTED_PCRS"). The quote selects these eight in the SHA-256 bank: selection bitmap
`97 43 00` ([`userland/nsh_attest/src/quote/select.rs:24`](../../userland/nsh_attest/src/quote/select.rs#L24 "bitmap")). `pcrDigest` is SHA-256 of the eight values in the order above
([`src/security/attest_doc/produce_judge.rs:49`](../../src/security/attest_doc/produce_judge.rs#L49 "sha256"), [`userland/nsh_attest/src/quote/select.rs:35`](../../userland/nsh_attest/src/quote/select.rs#L35 "pcr_digest")).
