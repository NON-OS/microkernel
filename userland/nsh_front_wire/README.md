# nsh_front_wire

`nsh_front_wire` is the IPC wire between `nsh.front`, which holds Network, and `nsh.attest`, which holds AttestRead and the host keys: a fixed 12-byte header (magic `NFW1`, version, op, status, body length) and an optional body, with no allocation ([`lib.rs:17`](src/lib.rs#L17 "nsh")). The split keeps the capsule that asks the kernel for a quote off the network, and `nsh.front` never sees a host secret ([`lib.rs:18`](src/lib.rs#L18 "quote")). Both capsules link it, `capsule_nsh_front` and `capsule_nsh_attest`, with `nsh_front_proofs` and `nsh_server_proofs` on the host (their `Cargo.toml`). `no_std`, `forbid(unsafe_code)`. Protocol pages are in [nsh](../../docs/nsh/README.md).

| Op | Request body | Answer |
|---|---|---|
| 0 [`OP_HEALTH`](src/lib.rs#L40 "OP_HEALTH") | none | empty OK |
| 1 [`OP_DOC`](src/lib.rs#L42 "OP_DOC") | 32-byte challenge | the kernel attestation document bound to it |
| 2 [`OP_ENTRIES`](src/lib.rs#L44 "OP_ENTRIES") | none | the attestation registry entries |
| 3 [`OP_KEYS`](src/lib.rs#L48 "OP_KEYS") | none | Ed25519 and ML-DSA-65 public keys, 1984 bytes |
| 4 [`OP_SIGN`](src/lib.rs#L51 "OP_SIGN") | 64-byte digest | Ed25519 then ML-DSA-65 signature, 3373 bytes |
| 5 [`OP_RECORDS`](src/lib.rs#L53 "OP_RECORDS") | none | enrolment certificate, role table, its 32-byte key id, revocation list |

Statuses: OK, bad request, [`ST_REFUSED_CALLER`](src/lib.rs#L63 "ST_REFUSED_CALLER") (not the measured `nsh.front`), attest refused, overflow, [`ST_NO_TPM`](src/lib.rs#L70 "ST_NO_TPM") (nothing is faked in place of keys or attestation), no keys.

## What it holds

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs#L33 "MAGIC") | magic, ops, statuses, key and signature lengths |
| [`src/codec.rs`](src/codec.rs#L49 "parse") | `parse` checks magic and version; `write_header` |
| [`src/records.rs`](src/records.rs#L95 "split_records") | the `OP_RECORDS` body: each field capped, the whole under the kernel 1 MiB message; a short field, a field over its cap or trailing bytes do not split ([`records.rs:22`](src/records.rs#L22 "cap")) |

## Run it

```
cargo test --manifest-path userland/nsh_front_proofs/Cargo.toml
```

The crate itself has no tests (0 run here on 2026-12-14); see [nsh_front_proofs](../nsh_front_proofs/README.md).

## Limits

- Framing only; which caller is the measured `nsh.front` is checked in `capsule_nsh_attest`.
