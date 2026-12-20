# NONOS kernel signing tool: signature format, verification and operations

This page covers the signature bundle and footer, how the public keys are embedded, verification, the operational policy, troubleshooting and notes on the design.

## Signature format

The signed image:
```
+---------------------------+
| Kernel ELF                |  N bytes
+---------------------------+
| NKRSIG2 signature bundle  |  3445 bytes
+---------------------------+
| NONOSIMG footer           |  64 bytes
+---------------------------+
```

The bundle, in order: the magic `NKRSIG2\0` (8 bytes), the Ed25519 key id (32), the Ed25519 signature (64), the ML-DSA-65 key id (32), the ML-DSA-65 signature (3309). A key id is BLAKE3 in derive-key mode under `NONOS:KEYID:ED25519:v1` or `NONOS:KEYID:MLDSA65:v1` over the public key.

The footer, little-endian: magic `NONOSIMG`, version 1, flags 0, hash algorithm 1 (BLAKE3), signature algorithm 2 (Ed25519 plus ML-DSA-65), the total image size, the kernel offset and size, the signature offset and size, a zero proof offset and size, image version 1 and the rollback index. `embed-trailer` later rewrites the footer to point at the STARK trailer it appends.

Both signatures cover the 36-byte message, not the raw kernel bytes.

---

## Embedding the public keys

The tool prints the Ed25519 public key as a Rust array, but nothing pastes it anywhere. The bootloader `build.rs` derives the Ed25519 key from the seed at `NONOS_SIGNING_KEY`, or reads the raw key file `NONOS_TRUST_ANCHOR_PUBKEY` names, and reads the ML-DSA-65 key from `NONOS_MLDSA65_PUBKEY`.

---

## Verification

The `--verify` flag reads back the signed file, checks the footer magic, and verifies both signatures over the message rebuilt from the kernel bytes and `--rollback-index`:

```
=== Verification ===
NONOSIMG footer: PRESENT
Signature verification: PASSED
ML-DSA-65 verification: PASSED
```

---

## Operational policy

- Keep both seeds out of version control.
- Sign release kernels on the machine that holds the release keys, through the seal.
- Publish the hashes of the public keys with the release.

---

## Troubleshooting

**"Key file must be exactly 32 bytes"**
- Ed25519 seed must be 32 bytes. Generate with: `dd if=/dev/urandom bs=32 count=1 > key.bin`

**"--mldsa65-key is required for kernel signing"** or **"--mldsa65-pub is required"**
- Both ML-DSA-65 files are mandatory; there is no Ed25519-only mode

**A verification failure**
- Key mismatch between signing and verification
- `--rollback-index` differs from the one signed

---

## Notes

**Two signature algorithms.** Ed25519 is small and fast; ML-DSA-65 is a post-quantum signature. The loader requires both, so breaking one algorithm is not enough to sign a kernel.

**The printed BLAKE3 hashes.** BLAKE3 is used throughout NØNOS for fingerprinting. The printed hashes let you check the kernel and public key across builds.

**More keys.** The tool signs with exactly one Ed25519 and one ML-DSA-65 signature per kernel. For key rotation, build a bootloader with the new public keys before deploying kernels signed with them.
