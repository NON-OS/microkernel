# Boot chain and signatures: the kernel image and its keys

This page covers the signature algorithms, the layout of the signed kernel image, where the public keys live and what the loader does with its verdict.

## Algorithms

Key files, certificates, [manifests](../overview/glossary-linux-personality.md#manifest) and the trust-anchor policy name the algorithm of each key and signature in one byte, `AlgId`: `0x01` Ed25519, `0x02` ML-DSA-44, `0x03` ML-DSA-65, `0x04` ML-DSA-87 ([`nonos-sign/src/algs/alg_id.rs:21-28`](../../nonos-sign/src/algs/alg_id.rs#L21-L28 "AlgId")). The kernel decodes the same four values, but its `verify` checks only Ed25519 and ML-DSA-65 and returns `Unsupported` for the other two ([`src/crypto/asymmetric/alg_id/verify.rs:45-47`](../../src/crypto/asymmetric/alg_id/verify.rs#L45-L47 "Unsupported")). The signer refuses them earlier: `parse_alg` knows only `ed25519` and `mldsa65` ([`nonos-sign/src/algs/alg_id.rs:83-86`](../../nonos-sign/src/algs/alg_id.rs#L83-L86 "mldsa65")). A signed kernel image carries no such byte: its signature blob has the fixed layout shown below.

| Algorithm | Public key | Signature |
|---|---|---|
| Ed25519 | 32 bytes | 64 bytes |
| ML-DSA-65 | 1952 bytes | 3309 bytes |

The sizes are `ED25519_PUBKEY_BYTES` and its neighbours ([`src/crypto/asymmetric/alg_id/lengths.rs:19-26`](../../src/crypto/asymmetric/alg_id/lengths.rs#L19-L26 "ED25519_PUBKEY_BYTES")). ML-DSA-65 is one of the three parameter sets of [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final). The kernel builds it from the portable PQClean `clean` code under `third_party/pqclean`, and `compile_pqclean_mldsa` picks ML-DSA-65 unless the `mldsa5` or `mldsa2` feature asks for another set (`build.rs:229-235`). For ML-DSA-65 the signer secret-key file holds the whole 4032-byte secret key, because that code has no seeded key generation, as `seed_len` notes ([`nonos-sign/src/algs/alg_id.rs:60-71`](../../nonos-sign/src/algs/alg_id.rs#L60-L71 "seed_len")).

`capsule-sign keygen` writes key files that start with a magic: `NONOSSK1` for a secret key, `NONOSPK1` for a public key ([`nonos-sign/src/keys/format.rs:18`](../../nonos-sign/src/keys/format.rs#L18 "NONOSPK1")). Certificates and manifests need one valid signature of each algorithm: `NONOS_PRODUCTION_POLICY` lists both as required ([`src/security/nonos_id_cert/policy.rs:28-29`](../../src/security/nonos_id_cert/policy.rs#L28-L29 "NONOS_PRODUCTION_POLICY")).

## The kernel image

`sign-kernel` signs a 36-byte message: the BLAKE3 hash of the kernel ELF, then the rollback index as a little-endian `u32`, built by `signed_message` ([`nonos-bootloader/tools/sign-kernel/src/message.rs:17-22`](../../nonos-bootloader/tools/sign-kernel/src/message.rs#L17-L22 "signed_message")). `sign_ed25519` and `sign_mldsa65` both sign that one message ([`nonos-bootloader/tools/sign-kernel/src/main.rs:46-51`](../../nonos-bootloader/tools/sign-kernel/src/main.rs#L46-L51 "sign_mldsa65")). `release_signature_blob` packs the two signatures with a key id for each ([`nonos-bootloader/tools/sign-kernel/src/release_signature_blob.rs:21-34`](../../nonos-bootloader/tools/sign-kernel/src/release_signature_blob.rs#L21-L34 "release_signature_blob")):

| Offset | Size | Field |
|---|---|---|
| 0 | 8 | magic `NKRSIG2\0` |
| 8 | 32 | Ed25519 key id |
| 40 | 64 | Ed25519 signature |
| 104 | 32 | ML-DSA-65 key id |
| 136 | 3309 | ML-DSA-65 signature |

A key id is BLAKE3 in derive-key mode over the public key, under the context `NONOS:KEYID:ED25519:v1` in `ed25519_key_id` ([`nonos-bootloader/tools/sign-kernel/src/key_id_ed25519.rs:17-21`](../../nonos-bootloader/tools/sign-kernel/src/key_id_ed25519.rs#L17-L21 "ed25519_key_id")) and `NONOS:KEYID:MLDSA65:v1` in `mldsa65_key_id` ([`nonos-bootloader/tools/sign-kernel/src/key_id_mldsa65.rs:17-21`](../../nonos-bootloader/tools/sign-kernel/src/key_id_mldsa65.rs#L17-L21 "mldsa65_key_id")).

`write_signed_kernel` writes the ELF, the signature blob, then a 64-byte footer ([`nonos-bootloader/tools/sign-kernel/src/write_signed_kernel.rs:25-46`](../../nonos-bootloader/tools/sign-kernel/src/write_signed_kernel.rs#L25-L46 "write_signed_kernel")). `embed-trailer` then puts the kernel [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) between the blob and the footer and writes the footer again, in `assemble_attested_image` ([`nonos-bootloader/tools/embed-trailer/src/embed/assemble.rs:27-50`](../../nonos-bootloader/tools/embed-trailer/src/embed/assemble.rs#L27-L50 "assemble_attested_image")). It refuses a trailer that does not start with `MAGIC_V4`, unless it was asked for a path-only [development image](../overview/glossary-claim-epoch.md#development-image) ([`nonos-bootloader/tools/embed-trailer/src/embed/assemble.rs:27-35`](../../nonos-bootloader/tools/embed-trailer/src/embed/assemble.rs#L27-L35 "assemble_attested_image")). The footer, little-endian:

| Offset | Size | Field |
|---|---|---|
| 0 | 8 | magic `NONOSIMG` |
| 8 | 2 | footer version, 1 |
| 10 | 2 | flags, 1 when a trailer is present |
| 12 | 1 | hash algorithm, 1 for BLAKE3 |
| 13 | 1 | signature algorithm, 2 for Ed25519 with ML-DSA-65 |
| 16 | 8 | total image size |
| 24 | 4 and 4 | kernel offset 0, kernel size |
| 32 | 4 and 4 | signature offset, signature size |
| 40 | 4 and 4 | trailer offset, trailer size |
| 48 | 4 | image version, always 1 |
| 56 | 4 | rollback index |

`create_image_footer` writes these fields, with `FLAG_HAS_ZK_PROOF` as the flag ([`nonos-bootloader/tools/embed-trailer/src/footer/create.rs:31-46`](../../nonos-bootloader/tools/embed-trailer/src/footer/create.rs#L31-L46 "FLAG_HAS_ZK_PROOF")). The make rules build `kernel_signed.bin` with `sign-kernel` at `NONOS_ROLLBACK_INDEX`, then `kernel_attested.bin` with `embed-trailer` ([`mk/20-build.mk:1772-1790`](../../mk/20-build.mk#L1772-L1790 "EMBED_TOOL")). The [seal](../overview/glossary-rollback-index.md#seal) runs the same two tools in `sign_kernel` with the release keys ([`tools/nonos_seal/chain.py:65-74`](../../tools/nonos_seal/chain.py#L65-L74 "sign_kernel")). The image goes onto the [ESP](../overview/glossary-dma-pool.md#esp) as `EFI/nonos/kernel.bin`, beside `EFI/Boot/BOOTX64.EFI`, `EFI/nonos/bootloader.trailer` and `EFI/nonos/boot_root.approval` (`ESP_DIR`, [`mk/20-build.mk:1827-1833`](../../mk/20-build.mk#L1827-L1833 "ESP_DIR")).

## Keys and where their public halves live

| Key | Algorithms | Signs | Public half | Checked by |
|---|---|---|---|---|
| Kernel signing | Ed25519 and ML-DSA-65 | the kernel image | compiled into the loader | the loader |
| [Trust anchor](../overview/glossary-stark-proof.md#trust-anchor) | Ed25519 and ML-DSA-65 | every [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) | sealed into the trust-anchor policy, compiled into the kernel | the kernel, at spawn |
| [Publisher](../overview/glossary-peer-list.md#publisher), one per capsule | Ed25519 and ML-DSA-65 | that capsule manifest | inside the capsule certificate | the kernel, at spawn |
| Device policy | ECDSA P-256 | the [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record) and the kernel approval | compiled into the kernel | the kernel and the TPM |
| Secure Boot db | as enrolled in the firmware | `BOOTX64.EFI` | enrolled in the firmware | the firmware |

The loader takes the two kernel signing keys at build time. `resolve_public_key` reads the Ed25519 key from the 32-byte file `NONOS_TRUST_ANCHOR_PUBKEY` names, or derives it from the seed at `NONOS_SIGNING_KEY` ([`nonos-bootloader/build.rs:14-38`](../../nonos-bootloader/build.rs#L14-L38 "NONOS_TRUST_ANCHOR_PUBKEY")). `resolve_mldsa65_public_key` reads `NONOS_MLDSA65_PUBKEY`, a 1963-byte `NONOSPK1` file whose algorithm byte must be `0x03` and whose key is 1952 bytes ([`nonos-bootloader/build_trust/public_key.rs:42-66`](../../nonos-bootloader/build_trust/public_key.rs#L42-L66 "resolve_mldsa65_public_key")). The loader keeps them as `NONOS_PUBLIC_KEY` and `NONOS_MLDSA65_PUBLIC_KEY`, with the Ed25519 key id in `NONOS_KEY_ID` ([`nonos-bootloader/build_trust/keys.rs:37-62`](../../nonos-bootloader/build_trust/keys.rs#L37-L62 "NONOS_KEY_ID")). `compute_key_id` uses the same `NONOS:KEYID:ED25519:v1` context as the signer ([`nonos-bootloader/build_trust/signing_key.rs:59-63`](../../nonos-bootloader/build_trust/signing_key.rs#L59-L63 "compute_key_id")).

A loader built with the `production`, `hardened-production` or `hardened` feature counts as production in `production_mode` ([`nonos-bootloader/build.rs:58-60`](../../nonos-bootloader/build.rs#L58-L60 "production_mode")). Such a build stops without `NONOS_MLDSA65_PUBKEY`, stops when the device policy key is missing or all zero (`nonos-bootloader/build_trust/policy_key.rs`), and never generates a signing key. Any other build that is given neither `NONOS_TRUST_ANCHOR_PUBKEY` nor `NONOS_SIGNING_KEY` uses `keys/signing_key_v1.bin` if a seed is there, and otherwise stops with a message naming the variables to set; it never writes a key into the tree (`resolve_signing_key_path`, [`nonos-bootloader/build_trust/signing_key.rs:17-47`](../../nonos-bootloader/build_trust/signing_key.rs#L17-L47 "resolve_signing_key_path")). `nonos-ci/check-build-writes.py` holds the build script to writing only under its `OUT_DIR`, and its `--selftest` shows each mutant that writes elsewhere fails, as `run-static-checks.sh` runs it.

The flake builds the loader from public files only: `kernel_signing_ed25519.pub` and `kernel_mldsa65.pub` under `nonos-data/trust/keys/`, and the kernel root, and it stops if one is missing (`kernelKeys`, [`tools/nix/image.nix:287-316`](../../tools/nix/image.nix#L287-L316 "kernelKeys")). The seal writes those two files in `kernel_public_halves`, deriving the Ed25519 half from the kernel signing seed ([`tools/nonos_seal/keys.py:115-129`](../../tools/nonos_seal/keys.py#L115-L129 "kernel_public_halves")).

The public keys of the trust anchor are `nonos_trust_anchor_ed25519.pub` and `nonos_trust_anchor_mldsa65.pub` in the same directory (`NONOS_TA_ED25519_PUB`, [`mk/20-build.mk:372-374`](../../mk/20-build.mk#L372-L374 "NONOS_TA_ED25519_PUB")). `capsule-sign mk-trust-policy` seals them into the trust-anchor policy at `NONOS_TRUST_ANCHOR_EPOCH` 1, valid from 2026-01-01 to 2030-01-01 ([`mk/20-build.mk:380-382`](../../mk/20-build.mk#L380-L382 "NONOS_TRUST_ANCHOR_EPOCH"), [`mk/20-build.mk:664-673`](../../mk/20-build.mk#L664-L673 "mk-trust-policy")). The kernel compiles that policy in as `BAKED_TRUST_ANCHOR_POLICY`, and a missing file breaks the build ([`src/security/nonos_trust_anchor/baked.rs:25-26`](../../src/security/nonos_trust_anchor/baked.rs#L25-L26 "BAKED_TRUST_ANCHOR_POLICY")). Each capsule publisher keys are `<capsule>_publisher_ed25519.pub` and `<capsule>_publisher_mldsa65.pub` in the same directory (`_NONOS_CAPSULE_KEY_PUB_PREFIX`, [`nonos-mk/capsule.mk:89`](../../nonos-mk/capsule.mk#L89 "_NONOS_CAPSULE_KEY_PUB_PREFIX"), [`nonos-mk/capsule.mk:111-113`](../../nonos-mk/capsule.mk#L111-L113 "_NONOS_CAPSULE_KEY_PUB_PREFIX")).

The build script of the kernel stages the device policy key 64-byte public half, x then y, from `device_policy_p256.pub` under `nonos-data/trust/policy/`, or from the file `NONOS_DEVICE_POLICY_PUBKEY` names. With neither it writes 64 zero bytes, and the kernel then treats the key as absent; a file of any other length, or a named file that cannot be read, stops the build, in `stage_device_policy_key` ([`build_trust_stage.rs:53-67`](../../build_trust_stage.rs#L53-L67 "stage_device_policy_key")). Its uses are on [Measured boot and the TPM](measured-boot-and-tpm.md) and [Device secrets and keys](device-secrets-and-keys.md).

## What the loader does with its verdict

The loader verdict on a kernel arrives as four flags: the image carries a trailer without a STARK, a signature is present, the signature is valid, the kernel is attested. The code that computes them is the loader verification module, which these pages do not describe. `verify_signature` acts on the flags in that order ([`nonos-bootloader/src/boot/crypto/signature/verify.rs:27-41`](../../nonos-bootloader/src/boot/crypto/signature/verify.rs#L27-L41 "verify_signature")):

- A trailer without a [STARK proof](../overview/glossary-stark-proof.md#stark-proof), or of a kind this loader does not take: `handle_no_stark` stops the boot in every mode, with `The kernel has no STARK attestation` (`nonos-bootloader/src/boot/crypto/signature/error.rs`).
- No signature: `handle_no_signature` stops the boot in every mode that `requires_signature`, and only warns in Development ([`nonos-bootloader/src/boot/crypto/signature/error.rs:28-43`](../../nonos-bootloader/src/boot/crypto/signature/error.rs#L28-L43 "requires_signature")).
- An invalid signature: `handle_invalid_signature` follows the same rule ([`nonos-bootloader/src/boot/crypto/signature/error.rs:44-59`](../../nonos-bootloader/src/boot/crypto/signature/error.rs#L44-L59 "handle_invalid_signature")).
- A signed kernel whose trailer does not verify: `handle_failed_attestation` stops the boot in every mode, Development included ([`nonos-bootloader/src/boot/crypto/signature/error.rs:66-74`](../../nonos-bootloader/src/boot/crypto/signature/error.rs#L66-L74 "handle_failed_attestation")).

`attest_kernel` reads the attested flag again and calls `fatal_reset` for any kernel that is not enrolled, again in every mode, so Development still needs an enrolled kernel, signed or not, as the description of the mode says: `Unsigned kernel allowed; the kernel STARK is still required` ([`nonos-bootloader/src/boot/attestation/kernel_gate.rs:42-53`](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L42-L53 "fatal_reset"), `description`, [`nonos-bootloader/src/menu/types/mode.rs:41-43`](../../nonos-bootloader/src/menu/types/mode.rs#L41-L43 "description")). `fatal_reset` prints `[FATAL]` and the reason, then `System will restart...`, holds them for 30 seconds where no screen has shown the reason, then asks the firmware for a warm reset with `LOAD_ERROR` and the reason as the reset data ([`nonos-bootloader/src/boot/util/reset.rs:45-46`](../../nonos-bootloader/src/boot/util/reset.rs#L45-L46 "LOAD_ERROR")).

`requires_signature` is false only for Development ([`nonos-bootloader/src/menu/types/mode.rs:53-55`](../../nonos-bootloader/src/menu/types/mode.rs#L53-L55 "requires_signature")). Development is not in the boot menu, whose `ENTRIES` start at Standard ([`nonos-bootloader/src/bootmenu/entries.rs:41-51`](../../nonos-bootloader/src/bootmenu/entries.rs#L41-L51 "ENTRIES")). It is reached only by holding F12 on a loader built with the `dev-mode` feature, and `dev_override` refuses it while Secure Boot is on ([`nonos-bootloader/src/entry/dev.rs:23-43`](../../nonos-bootloader/src/entry/dev.rs#L23-L43 "dev_override")). The `dev-qemu` feature turns on `dev-mode` together with `dev-attest`; `standard`, `hardened`, `production` and `hardened-production` do not include it ([`nonos-bootloader/Cargo.toml:76-85`](../../nonos-bootloader/Cargo.toml#L76-L85 "production")). Standard, Safe Mode, Air-Gapped, Recovery and the install entry list what is checked before the kernel runs as `STD`, `ED25519 · ML-DSA-65 · STARK · ROLLBACK · RNG`, and Hardened lists `STANDARD + SECURE BOOT · PK · DB · TPM 2.0` ([`nonos-bootloader/src/bootmenu/entries.rs:41-67`](../../nonos-bootloader/src/bootmenu/entries.rs#L41-L67 "ENTRIES")). The [boot modes](../install/boot-modes.md) page covers the menu itself.
