# Signing a release first stage: steps 1 to 3

This page covers building and signing the kernel and building `boot.bin`
around it.

## 1. The kernel, on the build host

    make nonos-mk-arm
    nonos-stark-enroll kernel kernel.enrolled.elf \
        kernel_attest_root.bin kernel.zk_trailer.bin

Enrolment runs on a copy of the ELF, and that copy is what gets signed, so
the bytes the root measures are the bytes the stage is handed
([`mk/20-build.mk:233`](../../mk/20-build.mk#L233 "nonos-mk-arm-esp")). The root, `kernel_attest_root.bin`,
is public.

## 2. Signing the kernel, on the release signer Mac

    sign-kernel --key <release ed25519 seed> \
        --mldsa65-key <release mldsa65 seed> --mldsa65-pub <release mldsa65.pub> \
        --input kernel.enrolled.elf --output kernel_signed.bin \
        --rollback-index N --verify

`N` is the release rollback index. It is signed into the kernel under
both signatures, and stage 1 reads it
([`kernel_check.rs:97`](../../nonos-apple-stage1/src/kernel_check.rs#L97 "rollback_index")). Back on the build host,
`embed-trailer --input kernel_signed.bin --output kernel_attested.bin
--proof-file kernel.zk_trailer.bin` adds the self-attestation trailer.

## 3. boot.bin, on the build host

    make nonos-mk-apple-boot-object \
        NONOS_TRUST_ANCHOR_PUBKEY=<release ed25519.pub> \
        KERNEL_MLDSA65_PUB=<release mldsa65.pub> \
        ARM_KERNEL_ATTEST_ROOT_BIN=kernel_attest_root.bin \
        APPLE_ROLLBACK_FLOOR=N \
        APPLE_KERNEL=kernel_attested.bin

Each of the five must be named, on the command line or in the environment,
and each file must exist; otherwise the target stops. It never falls back
to the defaults under the keys directory, whose make rules would generate a
key ([`mk/20-build.mk:1890`](../../mk/20-build.mk#L1890 "apple_named"), [`mk/20-build.mk:1924`](../../mk/20-build.mk#L1924 "nonos-mk-apple-boot-object")).

- `NONOS_TRUST_ANCHOR_PUBKEY` is the 32-byte raw Ed25519 public key.
- `KERNEL_MLDSA65_PUB` is the key tools' envelope: `NONOSPK1`, the
  algorithm byte, a big-endian length, then the 1952-byte key, 1963 bytes
  in all ([`enveloped`](../../tools/nonos-install-mac/src/dev_trust.rs#L24 "enveloped")). make
  hands it to the build of the stage as `NONOS_MLDSA65_PUBKEY`.
- `ARM_KERNEL_ATTEST_ROOT_BIN` is the 32-byte root from step 1. The stage
  is built against it, and its `build.rs` stops without one.
- `APPLE_ROLLBACK_FLOOR` is the lowest kernel rollback index the stage
  admits. Unset, the build stops ([`build.rs:60`](../../nonos-apple-stage1/build.rs#L60 "named")). Its
  meaning is in [rollback.md](rollback.md).
- `APPLE_KERNEL` is the signed, attested kernel from step 2.

The target builds the raw stage (`nonos-mk-apple-stage1`), then
`tools/nonos-apple-boot-object` appends the kernel where the stage looks
for it: the raw image padded to its `__image_end` symbol, a header of
`NONOSKRN` and the kernel length, then the kernel
([`carry.rs:28`](../../nonos-apple-stage1/src/carry.rs#L28 "MAGIC")).

Before it appends the kernel, the tool admits it as the stage does
([`compose.rs:66`](../../tools/nonos-apple-boot-object/src/compose.rs#L66 "admit")), with the code of the stage itself mounted from
its source ([`lib.rs:45`](../../tools/nonos-apple-boot-object/src/lib.rs#L45 "kernel_check")):

1. [`kernel_check::signed`](../../nonos-apple-stage1/src/kernel_check.rs#L86 "signed"): the image format, the two signers' ids, and both
   signatures over the kernel BLAKE3 hash and rollback index.
2. [`admitted::admit`](../../nonos-apple-stage1/src/admitted.rs#L45 "admit"): the rollback index against `APPLE_ROLLBACK_FLOOR`
   first, then the self-attestation trailer, whose Merkle path and STARK
   proof must hold under `ARM_KERNEL_ATTEST_ROOT_BIN`
   (`nonos-bootloader/src/kernel_verify/self_attest_check.rs`, the check
   the stage and the UEFI loader run against their baked-in root).

It then reads the whole object back as the stage does, and prints its size,
the kernel rollback index and the SHA-256 of the object. The result is
`target/apple-stage1/boot-object/boot.bin`.
