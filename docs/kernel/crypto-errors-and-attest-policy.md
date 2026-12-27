# Crypto error type and the attestation policy record

Two small value definitions the kernel shares across many callers. `src/crypto/error.rs` defines `CryptoError`, the common error enum of the crypto subsystem, and `CryptoResult`. `src/security/attest_policy` defines the 88-byte record `MkAttestPolicy` returns: the roots, depths and epochs of the kernel tree the boot chain checked and the capsule tree the spawn gate checks, with an absent tree all zero and its flag clear. Linked from [The kernel](README.md), next to [Crypto exports](crypto-exports.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    handoff[boot handoff policy] -->|kernel Tree| enc[encode]
    pub[capsule_attest published] -->|capsule Tree| enc
    enc -->|88 bytes| call[MkAttestPolicy]
    call -->|write_user_bytes| cap[capsule buffer]
    call -->|buffer under 88 bytes| nomem[ERRNO_NOMEM]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class enc,call ring0
    class cap ring3
    class handoff,pub trusted
    class nomem refused
```

## CryptoError

`CryptoError` is a `Copy` enum with twelve cases ([`src/crypto/error.rs:26-44`](../../src/crypto/error.rs#L26-L44 "CryptoError")), and `CryptoResult<T>` is `Result<T, CryptoError>` ([`src/crypto/error.rs:46`](../../src/crypto/error.rs#L46 "CryptoResult")). `src/crypto/mod.rs` declares the module and re-exports both at `crate::crypto` ([`src/crypto/mod.rs:27`](../../src/crypto/mod.rs#L27 "error"), [`src/crypto/mod.rs:38`](../../src/crypto/mod.rs#L38 "CryptoResult")).

| Case | Line |
|---|---|
| `AeadTagMismatch` | [`src/crypto/error.rs:27`](../../src/crypto/error.rs#L27 "AeadTagMismatch") |
| `InvalidLength`, `InvalidInput`, `BufferTooSmall` | [`src/crypto/error.rs:28`](../../src/crypto/error.rs#L28 "InvalidLength"), [`src/crypto/error.rs:31`](../../src/crypto/error.rs#L31 "InvalidInput"), [`src/crypto/error.rs:34`](../../src/crypto/error.rs#L34 "BufferTooSmall") |
| `KemError`, `SigError`, `VerificationFailed` | [`src/crypto/error.rs:29`](../../src/crypto/error.rs#L29 "KemError"), [`src/crypto/error.rs:30`](../../src/crypto/error.rs#L30 "SigError"), [`src/crypto/error.rs:35`](../../src/crypto/error.rs#L35 "VerificationFailed") |
| `InvalidKey`, `KeyNotFound` | [`src/crypto/error.rs:32`](../../src/crypto/error.rs#L32 "InvalidKey"), [`src/crypto/error.rs:33`](../../src/crypto/error.rs#L33 "KeyNotFound") |
| `InvalidState`, `AuthenticationFailed` | [`src/crypto/error.rs:36`](../../src/crypto/error.rs#L36 "InvalidState"), [`src/crypto/error.rs:37`](../../src/crypto/error.rs#L37 "AuthenticationFailed") |
| `InsufficientEntropy`: no hardware entropy, so key generation fails rather than fall back to the TSC | [`src/crypto/error.rs:39-43`](../../src/crypto/error.rs#L39-L43 "entropy") |

The cases group as the module comment lists them: AEAD, key management, signatures and validation ([`src/crypto/error.rs:17-23`](../../src/crypto/error.rs#L17-L23 "Common")). `get_bytes_secure` returns `InsufficientEntropy` when the seeded RNG cannot fill the buffer ([`src/crypto/random_api/basic.rs:45-47`](../../src/crypto/random_api/basic.rs#L45-L47 "RNG")), as does the wallet CSPRNG ([`src/crypto/random_api/basic.rs:46`](../../src/crypto/random_api/basic.rs#L46 "get_bytes_secure")). RSA key code returns `InvalidLength` and `SigError` ([`src/crypto/asymmetric/rsa/keys.rs:60`](../../src/crypto/asymmetric/rsa/keys.rs#L60 "InvalidLength"), [`src/crypto/asymmetric/rsa/keys.rs:82`](../../src/crypto/asymmetric/rsa/keys.rs#L82 "SigError")). The crypto system calls use their own error mapping in `syscall::dispatch::crypto::error` ([`src/syscall/dispatch/crypto/aead/decrypt.rs:23`](../../src/syscall/dispatch/crypto/aead/decrypt.rs#L23 "map_capsule_error")).

## The attestation policy record

The record names a release, never a machine: every value is the same on every machine running the same release, and it carries no local enrolment ([`src/security/attest_policy/mod.rs:25-27`](../../src/security/attest_policy/mod.rs#L25-L27 "machine")). A verifier needs the root, depth and epoch to tell which approved set a path proof meant ([`src/security/attest_policy/mod.rs:19-23`](../../src/security/attest_policy/mod.rs#L19-L23 "path")).

| Bytes | Field | Source |
|---|---|---|
| 0 | version, `RECORD_VERSION` 1 | [`src/security/attest_policy/record.rs:35`](../../src/security/attest_policy/record.rs#L35 "RECORD_VERSION") |
| 1 | flags: `KERNEL_CHECKED` bit 0, `CAPSULE_PATH_ROOT` bit 1 | [`src/security/attest_policy/record.rs:38-41`](../../src/security/attest_policy/record.rs#L38-L41 "boot") |
| 2, 3 | kernel and capsule tree depth | [`src/security/attest_policy/record.rs:23-24`](../../src/security/attest_policy/record.rs#L23-L24 "depth") |
| 4..8 | zero | [`src/security/attest_policy/record.rs:25`](../../src/security/attest_policy/record.rs#L25 "zero") |
| 8..16, 16..24 | boot epoch and policy epoch, u64 little-endian | [`src/security/attest_policy/record.rs:26-27`](../../src/security/attest_policy/record.rs#L26-L27 "epoch") |
| 24..56, 56..88 | kernel root and capsule root | [`src/security/attest_policy/record.rs:28-29`](../../src/security/attest_policy/record.rs#L28-L29 "root") |

`encode` writes the version, then each tree only when it is present; a tree with an all-zero root was never enrolled and is left out with its flag clear ([`src/security/attest_policy/record.rs:51-72`](../../src/security/attest_policy/record.rs#L51-L72 "tree")). `RECORD_LEN` is 88 ([`src/security/attest_policy/record.rs:36`](../../src/security/attest_policy/record.rs#L36 "RECORD_LEN")).

`sys_attest_policy` refuses a buffer shorter than the record with `ERRNO_NOMEM`, takes the kernel tree from the boot handoff policy when its `checked` field is set, takes the capsule tree from `capsule_attest::published`, encodes and copies the record out, and returns its length ([`src/syscall/microkernel/attest_policy.rs:27-46`](../../src/syscall/microkernel/attest_policy.rs#L27-L46 "sys_attest_policy")). It is a new call rather than new fields on `MkAttestStatus`, whose fixed `repr(C)` reply would overrun a capsule built against the older size ([`src/syscall/microkernel/attest_policy.rs:19-22`](../../src/syscall/microkernel/attest_policy.rs#L19-L22 "MkAttestStatus")). The capsule side parses the same layout in libc ([`userland/libc/src/attest_policy.rs:60`](../../userland/libc/src/attest_policy.rs#L60 "parse_attest_policy")), and `attest_doc_proofs` mounts both files by path ([`userland/attest_doc_proofs/src/lib.rs:59-65`](../../userland/attest_doc_proofs/src/lib.rs#L59-L65 "attest_policy")).

## Limits

- `CryptoError` has no `Display` and carries no detail beyond its case ([`src/crypto/error.rs:25`](../../src/crypto/error.rs#L25 "derive")).
- The record carries no local enrolment, so a root a user enrolled on one machine alone is not in it ([`src/security/attest_policy/mod.rs:26-27`](../../src/security/attest_policy/mod.rs#L26-L27 "enrolment")).

## Check it yourself

```sh
cargo test --manifest-path userland/attest_doc_proofs/Cargo.toml
grep -rn "crypto::CryptoError\|crypto::error::CryptoError" src --include=*.rs
```
