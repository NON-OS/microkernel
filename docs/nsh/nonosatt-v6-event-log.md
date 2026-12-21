# NONOSATT version 6: event log, PCR 14 and registry entries

This page covers the event log carried with a document, the use of PCR 14, and the registry entries.

## The event log

The log is the TCG crypto-agile format (TCG PC Client Platform Firmware
Profile). Its structures are little-endian, unlike those of the TPM
([`userland/nsh_attest/src/log/le.rs:22`](../../userland/nsh_attest/src/log/le.rs#L22 "Le")).

The first event is a `TCG_PCClientPCREvent` in the SHA-1 shape
([`userland/nsh_attest/src/log/header.rs:29`](../../userland/nsh_attest/src/log/header.rs#L29 "header")):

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
declared ([`userland/nsh_attest/src/log/header.rs:40`](../../userland/nsh_attest/src/log/header.rs#L40 "spec_id")).

Every later event is a `TCG_PCR_EVENT2` ([`userland/nsh_attest/src/log/event.rs:35`](../../userland/nsh_attest/src/log/event.rs#L35 "event")):

| Field | Size |
|---|---|
| PCR | `u32`, below 24 |
| type | `u32` |
| digest count | `u32`, equal to the number of declared banks |
| digests | each `alg: u16` and the digest size of the bank; each declared bank once, in any order |
| body size | `u32`, at most 65 536 |
| body | |

The log holds at most 4096 events after the header
([`userland/nsh_attest/src/log/mod.rs:57`](../../userland/nsh_attest/src/log/mod.rs#L57 "MAX_EVENTS")) and 1 048 576 bytes
([`userland/nsh_attest/src/consts.rs:40`](../../userland/nsh_attest/src/consts.rs#L40 "MAX_LOG")). A body is at most 65 536 bytes
([`userland/nsh_attest/src/log/mod.rs:59`](../../userland/nsh_attest/src/log/mod.rs#L59 "MAX_EVENT_BODY")).

## PCR 14

PCR 14 holds only the capsule events of the kernel, appended to the
log of the firmware. There is one event per distinct admitted capsule
([`src/security/capsule_measure/extend.rs:18`](../../src/security/capsule_measure/extend.rs#L18 "distinct")).

| Field | Value |
|---|---|
| PCR | 14 |
| type | `EV_NONOS_CAPSULE` = `0x4E4F4E01` ([`src/security/capsule_measure/event.rs:27`](../../src/security/capsule_measure/event.rs#L27 "EV_NONOS_CAPSULE")) |
| digests | one per bank the firmware log declares, each the digest of the bank of the body |
| body size | 65 |
| body | `cert: 32`, `verifier: 32`, `kind: u8` ([`src/security/capsule_measure/event.rs:33`](../../src/security/capsule_measure/event.rs#L33 "body")) |

| Kind | Name | Admitted by |
|---|---|---|
| 1 | `vendor` | admitted under the root of the vendor: in a release, its v5 path bound to its slot |
| 2 | `path-only` | its Merkle path alone, on a development image |
| 3 | `developer` | admitted under a root a person enrolled on this machine |
| 4 | `local-build` | a tag this machine made itself on a local build, with no proof |

The kinds are [`src/security/capsule_measure/kind.rs:22`](../../src/security/capsule_measure/kind.rs#L22 "VENDOR") to
[`src/security/capsule_measure/kind.rs:28`](../../src/security/capsule_measure/kind.rs#L28 "LOCAL_BUILD"); the client reads them in
[`userland/nsh_attest/src/log/admitted.rs:33`](../../userland/nsh_attest/src/log/admitted.rs#L33 "from_kind").

- `cert` is the SHA-256 digest of the capsule certificate
  ([`src/security/capsule_measure/admit.rs:31`](../../src/security/capsule_measure/admit.rs#L31 "sha256")).
- `verifier` is `SHA-256("nonos capsule path-only")` for a kind 2 capsule,
  and SHA-256 of the capsule trailer for any other kind
  ([`src/security/capsule_measure/kind.rs:45`](../../src/security/capsule_measure/kind.rs#L45 "verifier")).
- The SHA-256 digest of the event is SHA-256 of the body, so the kind is under
  what the TPM extended ([`userland/nsh_attest/src/log/pcr14.rs:41`](../../userland/nsh_attest/src/log/pcr14.rs#L41 "sha256")).
- A path or a local tag sets kind 2 or 4 whatever root took the capsule.
  Only the root of the vendor makes kind 1 ([`src/security/capsule_measure/kind.rs:34`](../../src/security/capsule_measure/kind.rs#L34 "kind")).

## Registry entries

The registry lists every capsule that passed the spawn gate and has not
exited ([`src/security/attest_registry/entry.rs:27`](../../src/security/attest_registry/entry.rs#L27 "AttestedCapsule")). The document carries only its root. nsh/1 carries the entries in
`HOST_PROOF` ([`userland/nsh_attest/src/evidence_verify.rs:59`](../../userland/nsh_attest/src/evidence_verify.rs#L59 "entries")).

Each entry is 45 bytes ([`src/security/attest_registry/format.rs:41`](../../src/security/attest_registry/format.rs#L41 "ENTRY_LEN"), [`src/security/attest_registry/entry.rs:48`](../../src/security/attest_registry/entry.rs#L48 "digest_input")):

| Offset | Field | Size | Encoding |
|---|---|---|---|
| 0 | `pid` | 4 | `u32` BE |
| 4 | `measurement` | 32 | the value the capsule proof was checked against |
| 36 | `caps` | 8 | `u64` BE capability mask, bit *i* = kernel capability *i* |
| 44 | `authority` | 1 | 0 vendor; 1 + slot for a developer root; 255 publisher |

```
registry_root = BLAKE3("nonos.attest.registry.v1" || count (u32 BE) || entries)
```

The domain is [`src/security/attest_registry/format.rs:32`](../../src/security/attest_registry/format.rs#L32 "DOMAIN") and the fold is
[`src/security/attest_registry/root.rs:33`](../../src/security/attest_registry/root.rs#L33 "registry_root").

- Entries are folded in ascending `pid` order, and sent in that order
  ([`src/security/attest_registry/order.rs:39`](../../src/security/attest_registry/order.rs#L39 "sorted_order"), [`src/security/attest_registry/dump.rs:54`](../../src/security/attest_registry/dump.rs#L54 "sorted_order")).
- `count` is the number of entries. A verifier takes it from the byte
  length divided by 45, never from a field it was handed
  ([`userland/nsh_attest/src/steps/registry.rs:46`](../../userland/nsh_attest/src/steps/registry.rs#L46 "ENTRY_LEN")).
- An empty registry hashes the domain and a zero count ([`src/security/attest_registry/root.rs:39`](../../src/security/attest_registry/root.rs#L39 "used")).
- The authority byte is inside the fold, so the same measurements under
  different authorities give different roots ([`src/security/attest_registry/entry.rs:53`](../../src/security/attest_registry/entry.rs#L53 "authority")).
- Bit 2 of `caps` is `Network` ([`userland/nsh_attest/src/steps/registry.rs:32`](../../userland/nsh_attest/src/steps/registry.rs#L32 "NETWORK")).
