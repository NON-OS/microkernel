# Kernel hash functions

The digests the kernel computes in ring 0 from `src/crypto/hash`: the SHA-2 family, RIPEMD-160 and the SHA-1 of the TPM bank, their callers and their tests; part of [The kernel](README.md).

## The module

`src/crypto/hash` holds five modules: `blake3`, `sha3`, `sha384`, `sha512` and `unified` ([`src/crypto/hash/mod.rs:20-24`](../../src/crypto/hash/mod.rs#L20-L24 "unified")). Its re-exports are the surface the rest of the crate names, and `tpm_bank_sha1` is re-exported only inside the crate ([`src/crypto/hash/mod.rs:26-32`](../../src/crypto/hash/mod.rs#L26-L32 "tpm_bank_sha1")). The `unified` module adds `Hash256`, a 32-byte array, and SHA-256, HMAC, HKDF, RIPEMD-160 and two forwarding wrappers ([`src/crypto/hash/unified/mod.rs:21-41`](../../src/crypto/hash/unified/mod.rs#L21-L41 "Hash256")). The code is portable Rust. The functions on this page take a byte slice and return a fixed-size byte array; only the HKDF expand functions return a `Result`.

| Function | Output | File |
|---|---|---|
| `sha256`, `sha256_hash` | 32 bytes | [`src/crypto/hash/unified/sha256.rs:19`](../../src/crypto/hash/unified/sha256.rs#L19 "sha256") |
| `sha384` | 48 bytes | [`src/crypto/hash/sha384.rs:35`](../../src/crypto/hash/sha384.rs#L35 "sha384") |
| `sha512`, `sha512_hash`, `Sha512` | 64 bytes | [`src/crypto/hash/sha512/mod.rs:25-36`](../../src/crypto/hash/sha512/mod.rs#L25-L36 "sha512") |
| `ripemd160` | 20 bytes | [`src/crypto/hash/unified/ripemd160.rs:187`](../../src/crypto/hash/unified/ripemd160.rs#L187 "ripemd160") |
| `tpm_bank_sha1` | 20 bytes | [`src/crypto/hash/unified/sha1_tpm.rs:26`](../../src/crypto/hash/unified/sha1_tpm.rs#L26 "tpm_bank_sha1") |
| `blake3_hash`, `sha3_256_hash` | 32 bytes | [`src/crypto/hash/unified/blake3.rs:20`](../../src/crypto/hash/unified/blake3.rs#L20 "blake3_hash"), [`src/crypto/hash/unified/sha3.rs:22`](../../src/crypto/hash/unified/sha3.rs#L22 "sha3_256_hash") |

SHA-3, Keccak, SHAKE and BLAKE3 are on [SHA-3 and BLAKE3](crypto-hashes-sha3-blake3.md). HMAC and HKDF are on [HMAC and HKDF](crypto-hashes-hmac-hkdf.md). The flat re-export path `crate::crypto::*` is on [Crypto exports](crypto-exports.md).

## SHA-256

`sha256` is one-shot only. It copies the input into a heap vector, appends the byte `0x80`, pads with zeros until the length is 56 modulo 64 bytes, and appends the bit length as a 64-bit big-endian word ([`src/crypto/hash/unified/sha256.rs:30-36`](../../src/crypto/hash/unified/sha256.rs#L30-L36 "bit_len")). Each 64-byte block expands to 64 schedule words ([`src/crypto/hash/unified/sha256.rs:59-63`](../../src/crypto/hash/unified/sha256.rs#L59-L63 "rotate_right")) and runs 64 rounds against the 64 constants `K` ([`src/crypto/hash/unified/sha256.rs:37-48`](../../src/crypto/hash/unified/sha256.rs#L37-L48 "K"), [`src/crypto/hash/unified/sha256.rs:66-81`](../../src/crypto/hash/unified/sha256.rs#L66-L81 "maj")). The eight state words are written out big-endian ([`src/crypto/hash/unified/sha256.rs:91-95`](../../src/crypto/hash/unified/sha256.rs#L91-L95 "to_be_bytes")). `sha256_hash` is an alias ([`src/crypto/hash/unified/sha256.rs:98-102`](../../src/crypto/hash/unified/sha256.rs#L98-L102 "sha256_hash")), and `crate::crypto::sha256::hash` is a third name for it ([`src/crypto/mod.rs:53-57`](../../src/crypto/mod.rs#L53-L57 "sha256")).

## SHA-512 and SHA-384

`Sha512` is incremental. It holds eight 64-bit state words, a 128-byte buffer, the buffered length and the message length in bits as a `u128` ([`src/crypto/hash/sha512/hasher.rs:23-28`](../../src/crypto/hash/sha512/hasher.rs#L23-L28 "bit_len")). `update` fills the buffer, compresses each full 128-byte block, and keeps the tail ([`src/crypto/hash/sha512/hasher.rs:53-80`](../../src/crypto/hash/sha512/hasher.rs#L53-L80 "update")). `finalize` appends `0x80`, pads with zeros to 112 modulo 128 bytes and appends the 16-byte big-endian bit length, then compresses one or two blocks ([`src/crypto/hash/sha512/hasher.rs:82-105`](../../src/crypto/hash/sha512/hasher.rs#L82-L105 "finalize")). The compression expands 80 schedule words and runs 80 rounds against the constants `K` ([`src/crypto/hash/sha512/hasher.rs:121-171`](../../src/crypto/hash/sha512/hasher.rs#L121-L171 "process_block"), [`src/crypto/hash/sha512/constants.rs:19`](../../src/crypto/hash/sha512/constants.rs#L19 "K")).

The state and buffer are cleared with volatile writes and a compiler fence after `finalize`, on `reset` and on drop ([`src/crypto/hash/sha512/hasher.rs:112-116`](../../src/crypto/hash/sha512/hasher.rs#L112-L116 "volatile_fill"), [`src/crypto/hash/sha512/hasher.rs:42-51`](../../src/crypto/hash/sha512/hasher.rs#L42-L51 "reset"), [`src/crypto/hash/sha512/hasher.rs:180-187`](../../src/crypto/hash/sha512/hasher.rs#L180-L187 "Drop")).

`sha384` reuses the SHA-512 engine. It replaces the initial state with `SHA384_IV`, the values of FIPS 180-4 section 5.3.4, through `set_state`, and keeps the first 48 bytes of the result ([`src/crypto/hash/sha384.rs:21-46`](../../src/crypto/hash/sha384.rs#L21-L46 "SHA384_IV"), [`src/crypto/hash/sha512/hasher.rs:36-40`](../../src/crypto/hash/sha512/hasher.rs#L36-L40 "set_state")).

## RIPEMD-160

The module comment names Bitcoin address generation (BIP32) as its use ([`src/crypto/hash/unified/ripemd160.rs:17-18`](../../src/crypto/hash/unified/ripemd160.rs#L17-L18 "BIP32")). Each 64-byte block runs two parallel lines of 80 steps, left and right, with their own word order, rotations and constants ([`src/crypto/hash/unified/ripemd160.rs:22-47`](../../src/crypto/hash/unified/ripemd160.rs#L22-L47 "K_LEFT"), [`src/crypto/hash/unified/ripemd160.rs:126-152`](../../src/crypto/hash/unified/ripemd160.rs#L126-L152 "f(j")). The five boolean functions change every 16 steps ([`src/crypto/hash/unified/ripemd160.rs:49-58`](../../src/crypto/hash/unified/ripemd160.rs#L49-L58 "fn f")). Padding ends with the bit length as a 64-bit little-endian word, and the state is written out little-endian ([`src/crypto/hash/unified/ripemd160.rs:162-183`](../../src/crypto/hash/unified/ripemd160.rs#L162-L183 "to_le_bytes")). No code in `src` outside `src/crypto/hash` calls it.

## SHA-1 for the TPM bank

`tpm_bank_sha1` is crate-private. Its module comment limits it to a TPM SHA-1 PCR bank: a verifier replays the SHA-256 bank, and every other caller hashes with SHA-256 or SHA-3 ([`src/crypto/hash/unified/sha1_tpm.rs:17-23`](../../src/crypto/hash/unified/sha1_tpm.rs#L17-L23 "SHA-1")). It pads as SHA-256 does and runs 80 rounds with four round functions of 20 rounds each ([`src/crypto/hash/unified/sha1_tpm.rs:29-65`](../../src/crypto/hash/unified/sha1_tpm.rs#L29-L65 "0x5A827999")).

Its one caller is the capsule measurement, which maps the TPM algorithm identifiers `0x0004`, `0x000B`, `0x000C` and `0x000D` to SHA-1, SHA-256, SHA-384 and SHA-512, and returns `None` for any other bank ([`src/security/capsule_measure/algs.rs:24-39`](../../src/security/capsule_measure/algs.rs#L24-L39 "ALG_SHA1")).

## Who calls the hashes

| Caller | Function | Where |
|---|---|---|
| Capability token material | keyed BLAKE3 | [`src/capabilities/token/material.rs:60`](../../src/capabilities/token/material.rs#L60 "new_keyed") |
| Boot entropy | BLAKE3 derive-key | [`src/arch/common/boot_entropy.rs:61`](../../src/arch/common/boot_entropy.rs#L61 "blake3_derive_key") |
| RNG seed mix | BLAKE3 `Hasher` | [`src/crypto/util/rng/global/mix.rs:25`](../../src/crypto/util/rng/global/mix.rs#L25 "Hasher") |
| BlockFS digest | `blake3_hash` | [`src/fs/blockfs/digest.rs:20`](../../src/fs/blockfs/digest.rs#L20 "blake3_hash") |
| Ed25519 signing | `sha512` | [`src/crypto/asymmetric/ed25519/signature.rs:77`](../../src/crypto/asymmetric/ed25519/signature.rs#L77 "sha512") |
| Keccak-256 system call | `keccak256` | [`src/syscall/dispatch/crypto/keccak/handler.rs:32`](../../src/syscall/dispatch/crypto/keccak/handler.rs#L32 "handle_crypto_keccak256") |
| SPHINCS+ | `shake256` | [`src/crypto/pqc/sphincs/hash.rs:35`](../../src/crypto/pqc/sphincs/hash.rs#L35 "shake256") |
| P-256 nonce of RFC 6979 | `hmac_sha256` | [`src/crypto/asymmetric/p256/ecdsa.rs:21-30`](../../src/crypto/asymmetric/p256/ecdsa.rs#L21-L30 "rfc6979_generate_k") |
| Labelled HKDF | `hkdf_expand` | [`src/crypto/core/api/hkdf.rs:32`](../../src/crypto/core/api/hkdf.rs#L32 "hkdf_expand") |
| Capsule measurement | SHA-1, SHA-256, SHA-384, SHA-512 | [`src/security/capsule_measure/algs.rs:31-39`](../../src/security/capsule_measure/algs.rs#L31-L39 "digest") |

## Limits and failure

No hash function here returns an error or panics on its input. `sha256` and `tpm_bank_sha1` hold a heap copy of the whole input while they run ([`src/crypto/hash/unified/sha256.rs:30`](../../src/crypto/hash/unified/sha256.rs#L30 "to_vec"), [`src/crypto/hash/unified/sha1_tpm.rs:29`](../../src/crypto/hash/unified/sha1_tpm.rs#L29 "to_vec")); `Sha512` and RIPEMD-160 work in a fixed buffer of one block. `Sha512` counts the length in a `u128` with a wrapping add ([`src/crypto/hash/sha512/hasher.rs:54`](../../src/crypto/hash/sha512/hasher.rs#L54 "wrapping_add")).

## Tests

The `crypto_proofs` [proof crate](../overview/glossary-peer-list.md#proof-crate) mounts the shipped files by `#[path]`: SHA-256, SHA-512, SHA-384, HMAC, HKDF, SHA-3 and BLAKE3 ([`userland/crypto_proofs/src/hash/mod.rs:21-64`](../../userland/crypto_proofs/src/hash/mod.rs#L21-L64 "path")). Its SHA-256 file holds the FIPS 180-4 vectors with the one-million-byte message ([`userland/crypto_proofs/src/sha256_tests.rs:20`](../../userland/crypto_proofs/src/sha256_tests.rs#L20 "FIPS 180-4"), [`userland/crypto_proofs/src/sha256_tests.rs:59`](../../userland/crypto_proofs/src/sha256_tests.rs#L59 "1,000,000")), its SHA-512 file the FIPS 180-4 vectors ([`userland/crypto_proofs/src/sha512_tests.rs:19`](../../userland/crypto_proofs/src/sha512_tests.rs#L19 "FIPS 180-4")), and its RSA PKCS#1 file checks a SHA-384 signature with the mounted `sha384` ([`userland/crypto_proofs/src/rsa_pkcs1_encoding_tests.rs:54`](../../userland/crypto_proofs/src/rsa_pkcs1_encoding_tests.rs#L54 "sha384")).

`nsh_attest_proofs` mounts `sha1_tpm.rs` and `sha256.rs` at the path the PCR 14 event builder names them ([`userland/nsh_attest_proofs/src/lib.rs:29-47`](../../userland/nsh_attest_proofs/src/lib.rs#L29-L47 "sha1_tpm.rs")). No proof crate mounts `ripemd160.rs`.
