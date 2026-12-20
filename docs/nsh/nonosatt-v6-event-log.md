# NONOSATT version 6: event log, PCR 14 and registry entries

This page covers the event log carried with a document, the use of PCR 14, and the registry entries.

## The event log

The log is the TCG crypto-agile format (TCG PC Client Platform Firmware
Profile). Its structures are little-endian, unlike those of the TPM.

The first event is a `TCG_PCClientPCREvent` in the SHA-1 shape:

| Field | Size |
|---|---|
| PCR | `u32` = 0 |
| type | `u32` = `EV_NO_ACTION` (3) |
| digest | 20, all zero |
| body size | `u32`, at most 65 536 |
| body | `TCG_EfiSpecIDEvent` |

`TCG_EfiSpecIDEvent`: signature `Spec ID Event03\0` (16), platform class
`u32`, version minor `u8` = 0, major `u8` = 2, errata `u8`, `uintnSize`
`u8` (1 or 2), bank count `u32` (at most 8), each bank `alg: u16`,
`size: u16` (1 to 64, each algorithm once), vendor info size `u8`, vendor
info. Nothing may follow. A 32-byte SHA-256 bank (`0x000B`) must be
declared.

Every later event is a `TCG_PCR_EVENT2`:

| Field | Size |
|---|---|
| PCR | `u32`, below 24 |
| type | `u32` |
| digest count | `u32`, equal to the number of declared banks |
| digests | each `alg: u16` and the digest size of the bank; each declared bank once, in any order |
| body size | `u32`, at most 65 536 |
| body | |

The log holds at most 4096 events after the header and 1 048 576 bytes.

Implemented in: `userland/nsh_attest/src/log/header.rs`, `userland/nsh_attest/src/log/event.rs`, `userland/nsh_attest/src/log/mod.rs`.

## PCR 14

PCR 14 holds only the capsule events of the kernel, appended to the
log of the firmware. There is one event per distinct admitted capsule.

| Field | Value |
|---|---|
| PCR | 14 |
| type | `EV_NONOS_CAPSULE` = `0x4E4F4E01` |
| digests | one per bank the firmware log declares, each the digest of the bank of the body |
| body size | 65 |
| body | `cert: 32`, `verifier: 32`, `kind: u8` |

| Kind | Name | Admitted by |
|---|---|---|
| 1 | `vendor` | admitted under the root of the vendor: in a release, its v5 path bound to its slot |
| 2 | `path-only` | its Merkle path alone, on a development image |
| 3 | `developer` | admitted under a root a person enrolled on this machine |
| 4 | `local-build` | a tag this machine made itself on a local build, with no proof |

- `cert` is the digest of the capsule certificate.
- `verifier` is `SHA-256("nonos capsule path-only")` for a kind 2 capsule,
  and SHA-256 of the capsule trailer for any other kind.
- The SHA-256 digest of the event is SHA-256 of the body, so the kind is under
  what the TPM extended.
- A path or a local tag sets kind 2 or 4 whatever root took the capsule.
  Only the root of the vendor makes kind 1.

Implemented in: `src/security/capsule_measure/event.rs`, `src/security/capsule_measure/kind.rs`, `userland/nsh_attest/src/log/pcr14.rs`, `userland/nsh_attest/src/log/admitted.rs`.

## Registry entries

The registry lists every capsule that passed the spawn gate and has not
exited. The document carries only its root. nsh/1 carries the entries in
`HOST_PROOF`.

Each entry is 45 bytes:

| Offset | Field | Size | Encoding |
|---|---|---|---|
| 0 | `pid` | 4 | `u32` BE |
| 4 | `measurement` | 32 | the value the capsule proof was checked against |
| 36 | `caps` | 8 | `u64` BE capability mask, bit *i* = kernel capability *i* |
| 44 | `authority` | 1 | 0 vendor; 1 + slot for a developer root; 255 publisher |

```
registry_root = BLAKE3("nonos.attest.registry.v1" || count (u32 BE) || entries)
```

- Entries are folded in ascending `pid` order, and sent in that order.
- `count` is the number of entries. A verifier takes it from the byte
  length divided by 45, never from a field it was handed.
- An empty registry hashes the domain and a zero count.
- The authority byte is inside the fold, so the same measurements under
  different authorities give different roots.
- Bit 2 of `caps` is `Network`.

Implemented in: `src/security/attest_registry/format.rs`, `src/security/attest_registry/entry.rs`, `src/security/attest_registry/root.rs`, `src/security/attest_registry/order.rs`, `src/security/attest_registry/dump.rs`, `userland/nsh_attest/src/steps/registry.rs`.
