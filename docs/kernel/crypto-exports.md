# Crypto exports, Base64 and acceleration flags

The flat re-export surface `crate::crypto::*` in `src/crypto/exports`, the Base64 decoder in `src/crypto/base64.rs` and the hardware acceleration flags in `src/crypto/hardware_accel.rs`; part of [The kernel](README.md).

## The flat export surface

`src/crypto/mod.rs` declares the crate modules, `base64`, `exports` and `hardware_accel` among them ([`src/crypto/mod.rs:23-35`](../../src/crypto/mod.rs#L23-L35 "hardware_accel")), and ends with `pub use exports::*`, so every name the export files re-export is reachable as `crate::crypto::name` ([`src/crypto/mod.rs:58`](../../src/crypto/mod.rs#L58 "exports")). The `exports` module itself is five files, each glob re-exported ([`src/crypto/exports/mod.rs:20-30`](../../src/crypto/exports/mod.rs#L20-L30 "pub use")). They hold no code of their own: each line is a `pub use`, some under a build feature and some under a new name.

| File | What it re-exports | Where |
|---|---|---|
| `asym_exports.rs` | Ed25519 `sign`, `verify`, `KeyPair`, `Signature`, `verify` again as `verify_ed25519`, and the modules `curve25519`, `ed25519`, `p256`, `rsa` | [`src/crypto/exports/asym_exports.rs:20-23`](../../src/crypto/exports/asym_exports.rs#L20-L23 "verify_ed25519") |
| `core_exports.rs` | the `certification` and `vault` modules, AEAD wrap and unwrap with the AES-256-GCM and ChaCha20-Poly1305 AEAD types, the crypto API functions, the sign and verify of the syscall layer, and the `Kem` and `Sig` traits | [`src/crypto/exports/core_exports.rs:17-33`](../../src/crypto/exports/core_exports.rs#L17-L33 "Ed25519Sig") |
| `hash_exports.rs` | BLAKE3 with `Hasher` as `Blake3Hasher` and `blake3_hash` also as `hash_blake3_hash`, SHA-3, Keccak, SHAKE, SHA-256, HMAC, HKDF, `Hash256`, `Hash512` | [`src/crypto/exports/hash_exports.rs:20-26`](../../src/crypto/exports/hash_exports.rs#L20-L26 "Blake3Hasher") |
| `pqc_exports.rs` | the post-quantum modules and the ML-KEM and ML-DSA-65 functions, types and sizes, by feature | [`src/crypto/exports/pqc_exports.rs:21-50`](../../src/crypto/exports/pqc_exports.rs#L21-L50 "pqc") |
| `sym_exports.rs` | `Aes128`, `Aes256`, and `BLOCK_SIZE` as `AES_BLOCK_SIZE` | [`src/crypto/exports/sym_exports.rs:20`](../../src/crypto/exports/sym_exports.rs#L20 "AES_BLOCK_SIZE") |

## Feature gates

The post-quantum names depend on the build features in `Cargo.toml` ([`Cargo.toml:1578-1586`](../../Cargo.toml#L1578-L1586 "pqc-unvetted")).

| Names | Present when | Where |
|---|---|---|
| `kyber` and its keygen, encapsulation, decapsulation and serialisation, with `CIPHERTEXT_BYTES`, `PUBLICKEY_BYTES`, `SECRETKEY_BYTES` as `KYBER_CT_BYTES`, `KYBER_PUB_BYTES`, `KYBER_SK_BYTES` | any of `mlkem512`, `mlkem768`, `mlkem1024` | [`src/crypto/exports/pqc_exports.rs:33-40`](../../src/crypto/exports/pqc_exports.rs#L33-L40 "KYBER_CT_BYTES") |
| `ml_dsa_65` and its keypair, sign, verify and serialisation, with sizes as `MLDSA65_PUB_BYTES`, `MLDSA65_SK_BYTES`, `MLDSA65_SIG_BYTES` | any of `mldsa2`, `mldsa3`, `mldsa5` | [`src/crypto/exports/pqc_exports.rs:42-50`](../../src/crypto/exports/pqc_exports.rs#L42-L50 "MLDSA65_SIG_BYTES") |
| `mceliece`, `ntru`, `sphincs` | `pqc-unvetted` | [`src/crypto/exports/pqc_exports.rs:23-31`](../../src/crypto/exports/pqc_exports.rs#L23-L31 "pqc-unvetted") |
| `quantum` | always | [`src/crypto/exports/pqc_exports.rs:29`](../../src/crypto/exports/pqc_exports.rs#L29 "quantum") |
| `KyberKem`, `MlDsa65Sig` traits | the ML-KEM and the ML-DSA features | [`src/crypto/exports/core_exports.rs:29-32`](../../src/crypto/exports/core_exports.rs#L29-L32 "MlDsa65Sig") |

## Who reaches crypto through it

Kernel code outside `src/crypto` names these items by the short path.

| Caller | Name | Where |
|---|---|---|
| Capability token material | `Blake3Hasher` | [`src/capabilities/token/material.rs:22`](../../src/capabilities/token/material.rs#L22 "Blake3Hasher") |
| IPC inbox, on taking a message | `secure_zero` | [`src/ipc/nonos_inbox/take.rs:46`](../../src/ipc/nonos_inbox/take.rs#L46 "secure_zero") |
| Data volume key switch | `secure_zero` | [`src/fs/blockfs_volume/keep_switch.rs:66`](../../src/fs/blockfs_volume/keep_switch.rs#L66 "secure_zero") |
| Trusted keys | `verify_signature` | [`src/security/crypto/trusted_keys.rs:60`](../../src/security/crypto/trusted_keys.rs#L60 "verify_signature") |
| Shutdown wipe | `vault` | [`src/security/hardening/memory_sanitization/shutdown_wipe.rs:69`](../../src/security/hardening/memory_sanitization/shutdown_wipe.rs#L69 "vault") |
| Post-quantum operations | `quantum` | [`src/security/quantum/pqc/pq_ops.rs:27`](../../src/security/quantum/pqc/pq_ops.rs#L27 "quantum") |
| P-256 nonce | `hmac_sha256` | [`src/crypto/asymmetric/p256/ecdsa.rs:30`](../../src/crypto/asymmetric/p256/ecdsa.rs#L30 "hmac_sha256") |

The hash functions behind these names are described on [Kernel hash functions](crypto-hashes.md).

## Base64 decode

`decode` takes a `&str` and returns the bytes or `Err(())` ([`src/crypto/base64.rs:24-26`](../../src/crypto/base64.rs#L24-L26 "decode")). It reads the standard alphabet: `A` to `Z` as 0 to 25, `a` to `z` as 26 to 51, `0` to `9` as 52 to 61, `+` as 62, `/` as 63, and `=` as the marker value 64. Any other byte fails the whole decode ([`src/crypto/base64.rs:38-52`](../../src/crypto/base64.rs#L38-L52 "Err")). Space, line feed, carriage return and tab are skipped ([`src/crypto/base64.rs:34-36`](../../src/crypto/base64.rs#L34-L36 "continue")).

Characters gather in a group of four. A full group gives one byte, then a second byte unless the third character is `=`, then a third byte unless the fourth is `=` ([`src/crypto/base64.rs:54-66`](../../src/crypto/base64.rs#L54-L66 "buf_len")). A group is decoded only when its fourth character arrives. There is no encoder in the file. No code in `src` calls `decode`, and no proof crate mounts the file.

## Hardware acceleration flags

The file keeps three atomic flags: `HARDWARE_ACCEL_ENABLED`, which starts true, and on x86_64 only `AES_NI_AVAILABLE` and `SHA_NI_AVAILABLE`, which start false; the comment above them says nothing reads them back yet ([`src/crypto/hardware_accel.rs:22-27`](../../src/crypto/hardware_accel.rs#L22-L27 "SHA_NI_AVAILABLE")). `init` runs CPU feature detection and stores its `aes_ni` and `sha` answers ([`src/crypto/hardware_accel.rs:29-36`](../../src/crypto/hardware_accel.rs#L29-L36 "CpuFeatures")); the AES-NI answer is CPUID leaf 1, ECX bit 25 ([`src/arch/x86_64/cpu/features/detect_leaf1.rs:43`](../../src/arch/x86_64/cpu/features/detect_leaf1.rs#L43 "aes_ni")). `is_enabled` returns the global switch ([`src/crypto/hardware_accel.rs:38-40`](../../src/crypto/hardware_accel.rs#L38-L40 "is_enabled")).

No code in `src` calls `init` or `is_enabled`, and no hash or cipher in the tree reads the flags. The hash code on [Kernel hash functions](crypto-hashes.md) is portable Rust either way.

## Tests

`admission_proofs` reads `core_exports.rs` as text and checks that the removed manifest verifier `application::nonos_signing` has no kernel export ([`userland/admission_proofs/src/legacy_manifest_tests.rs:8-14`](../../userland/admission_proofs/src/legacy_manifest_tests.rs#L8-L14 "nonos_signing")). The items the exports name are tested where they are defined; for the hashes see the tests section of [Kernel hash functions](crypto-hashes.md#tests).
