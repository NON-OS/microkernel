# HMAC and HKDF

The keyed hashes and key derivation of the unified hash surface: HMAC and HKDF over SHA-256 and over SHA-384, with their bounds, callers and tests; part of [The kernel](README.md), next to [Kernel hash functions](crypto-hashes.md).

## The functions

| Function | Hash | Output | Where |
|---|---|---|---|
| `hmac_sha256`, `hmac_verify` | SHA-256 | 32 bytes | [`src/crypto/hash/unified/hmac.rs:21-58`](../../src/crypto/hash/unified/hmac.rs#L21-L58 "hmac_verify") |
| `hmac_sha384`, `hmac_sha384_verify` | SHA-384 | 48 bytes | [`src/crypto/hash/unified/hmac_sha384.rs:27-65`](../../src/crypto/hash/unified/hmac_sha384.rs#L27-L65 "hmac_sha384_verify") |
| `hkdf_extract`, `hkdf_expand` | HMAC-SHA-256 | up to 8160 bytes | [`src/crypto/hash/unified/hkdf.rs:23-58`](../../src/crypto/hash/unified/hkdf.rs#L23-L58 "hkdf_expand") |
| `hkdf_extract_sha384`, `hkdf_expand_sha384` | HMAC-SHA-384 | up to 12,240 bytes | [`src/crypto/hash/unified/hkdf_sha384.rs:24-59`](../../src/crypto/hash/unified/hkdf_sha384.rs#L24-L59 "hkdf_expand_sha384") |

The module re-exports all eight ([`src/crypto/hash/unified/mod.rs:34-37`](../../src/crypto/hash/unified/mod.rs#L34-L37 "hmac_sha384_verify")). The SHA-384 pair names its standards in its module comments: HMAC as RFC 2104 with a 128-byte block and HKDF as RFC 5869 with a 48-byte PRK ([`src/crypto/hash/unified/hmac_sha384.rs:17-18`](../../src/crypto/hash/unified/hmac_sha384.rs#L17-L18 "RFC 2104"), [`src/crypto/hash/unified/hkdf_sha384.rs:17-18`](../../src/crypto/hash/unified/hkdf_sha384.rs#L17-L18 "RFC 5869")).

## HMAC

`hmac_sha256` builds a 64-byte key block: a key longer than 64 bytes is replaced by its SHA-256 digest, a shorter one is padded with zeros ([`src/crypto/hash/unified/hmac.rs:22-28`](../../src/crypto/hash/unified/hmac.rs#L22-L28 "key_block")). It XORs the block into an inner pad of `0x36` bytes and an outer pad of `0x5c` bytes ([`src/crypto/hash/unified/hmac.rs:29-34`](../../src/crypto/hash/unified/hmac.rs#L29-L34 "ipad")), and returns SHA-256 of the outer pad followed by SHA-256 of the inner pad and the message ([`src/crypto/hash/unified/hmac.rs:38-48`](../../src/crypto/hash/unified/hmac.rs#L38-L48 "inner_hash")). The key block, the inner pad and the outer pad are each cleared with `secure_zero` once used ([`src/crypto/hash/unified/hmac.rs:36`](../../src/crypto/hash/unified/hmac.rs#L36 "secure_zero"), [`src/crypto/hash/unified/hmac.rs:43`](../../src/crypto/hash/unified/hmac.rs#L43 "secure_zero"), [`src/crypto/hash/unified/hmac.rs:50`](../../src/crypto/hash/unified/hmac.rs#L50 "secure_zero")).

`hmac_sha384` is the same construction with `BLOCK_SIZE`, 128 bytes, and a long key hashed to 48 bytes ([`src/crypto/hash/unified/hmac_sha384.rs:24-41`](../../src/crypto/hash/unified/hmac_sha384.rs#L24-L41 "BLOCK_SIZE")).

Both verify functions recompute the MAC and compare it with `ct_eq` from the constant-time module ([`src/crypto/hash/unified/hmac.rs:55-58`](../../src/crypto/hash/unified/hmac.rs#L55-L58 "ct_eq"), [`src/crypto/hash/unified/hmac_sha384.rs:62-65`](../../src/crypto/hash/unified/hmac_sha384.rs#L62-L65 "ct_eq")).

A second HMAC with the same name lives in `src/crypto/util/hmac`: a generic construction over a block size and a hash function, with `hmac_sha256` and `hmac_sha512` on top ([`src/crypto/util/hmac/core.rs:25-31`](../../src/crypto/util/hmac/core.rs#L25-L31 "hmac_generic")). The flat path `crate::crypto::hmac_sha256` resolves to the unified one, through the hash re-exports ([`src/crypto/exports/hash_exports.rs:25`](../../src/crypto/exports/hash_exports.rs#L25 "hmac_sha256")).

## HKDF

`hkdf_extract` is HMAC with the salt as key and the input key material as message; with no salt it uses 32 zero bytes ([`src/crypto/hash/unified/hkdf.rs:23-27`](../../src/crypto/hash/unified/hkdf.rs#L23-L27 "hkdf_extract")). `hkdf_extract_sha384` uses 48 zero bytes ([`src/crypto/hash/unified/hkdf_sha384.rs:24-28`](../../src/crypto/hash/unified/hkdf_sha384.rs#L24-L28 "hkdf_extract_sha384")).

`hkdf_expand` fills the output buffer `okm` block by block. Block `i` is HMAC under the PRK of the previous block, the `info` bytes and a one-byte counter that starts at 1, and as much of it as still fits is copied out ([`src/crypto/hash/unified/hkdf.rs:33-52`](../../src/crypto/hash/unified/hkdf.rs#L33-L52 "counter")). The HMAC input is cleared after each block, and the last block and the previous block are cleared at the end ([`src/crypto/hash/unified/hkdf.rs:46`](../../src/crypto/hash/unified/hkdf.rs#L46 "secure_zero"), [`src/crypto/hash/unified/hkdf.rs:54-55`](../../src/crypto/hash/unified/hkdf.rs#L54-L55 "secure_zero")). `hkdf_expand_sha384` is the same with 48-byte blocks and takes its PRK as a slice ([`src/crypto/hash/unified/hkdf_sha384.rs:30-59`](../../src/crypto/hash/unified/hkdf_sha384.rs#L30-L59 "prk")).

## Limits and failure

The HMAC functions return no error; a key of any length is accepted. The expand functions refuse an output longer than 255 blocks before they compute anything:

| Function | Ceiling | Error | Where |
|---|---|---|---|
| `hkdf_expand` | `255 * 32`, 8160 bytes | `"hkdf: too large okm"` | [`src/crypto/hash/unified/hkdf.rs:30-32`](../../src/crypto/hash/unified/hkdf.rs#L30-L32 "too large okm") |
| `hkdf_expand_sha384` | `255 * 48`, 12,240 bytes | `"hkdf-sha384: too large okm"` | [`src/crypto/hash/unified/hkdf_sha384.rs:31-33`](../../src/crypto/hash/unified/hkdf_sha384.rs#L31-L33 "too large okm") |

The 255-block ceiling keeps the one-byte counter from wrapping. A zero-length `okm` returns `Ok(())` with no HMAC computed, since the loop runs while fewer bytes than asked have been made ([`src/crypto/hash/unified/hkdf.rs:37`](../../src/crypto/hash/unified/hkdf.rs#L37 "generated")).

## Callers

| Caller | Function | Where |
|---|---|---|
| P-256 deterministic nonce, RFC 6979 | `hmac_sha256` through the flat path | [`src/crypto/asymmetric/p256/ecdsa.rs:21-38`](../../src/crypto/asymmetric/p256/ecdsa.rs#L21-L38 "hmac_sha256") |
| `hkdf_expand_labeled`, the labelled expand of the crypto API | `hkdf_expand` | [`src/crypto/core/api/hkdf.rs:23-32`](../../src/crypto/core/api/hkdf.rs#L23-L32 "hkdf_expand") |

No code in `src` outside `src/crypto/hash` calls the SHA-384 HMAC or HKDF functions.

## Tests

`crypto_proofs` mounts `hmac.rs` and `hkdf.rs` as shipped, with the parent re-exports the files expect ([`userland/crypto_proofs/src/hash/mod.rs:34-42`](../../userland/crypto_proofs/src/hash/mod.rs#L34-L42 "hkdf")).

| File | What it checks | Where |
|---|---|---|
| `hmac_tests.rs` | RFC 4231 vectors, from a short key to a key larger than the block, and `hmac_verify` on a valid and a changed MAC | [`userland/crypto_proofs/src/hmac_tests.rs:23-25`](../../userland/crypto_proofs/src/hmac_tests.rs#L23-L25 "RFC 4231"), [`userland/crypto_proofs/src/hmac_tests.rs:94`](../../userland/crypto_proofs/src/hmac_tests.rs#L94 "hmac_verify_accepts_valid_and_rejects_tampered") |
| `hkdf_tests.rs` | RFC 5869 Appendix A vectors and the refusal of an output over the ceiling | [`userland/crypto_proofs/src/hkdf_tests.rs:23`](../../userland/crypto_proofs/src/hkdf_tests.rs#L23 "RFC 5869"), [`userland/crypto_proofs/src/hkdf_tests.rs:89`](../../userland/crypto_proofs/src/hkdf_tests.rs#L89 "hkdf_expand_rejects_oversized_output") |

`kernel_proofs` also reads `hmac.rs` as text in its consent record checks ([`userland/kernel_proofs/src/workbench_rule/consent_restore_record_tests.rs:25`](../../userland/kernel_proofs/src/workbench_rule/consent_restore_record_tests.rs#L25 "hmac.rs")). No proof crate mounts the SHA-384 pair.
