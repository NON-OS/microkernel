# Signing a release first stage for the Mac

This page is for the person who builds and signs a release of the first
stage (`boot.bin`) and the installer that places it on an Apple silicon
Mac. It lists what is built where, which keys each step reads, and the
order. The development path, with scratch keys, is
[install-a1-dev.md](install-a1-dev.md).

## Where each step runs

The build host holds only public material: the release Ed25519 public key
and the release ML-DSA-65 public key. The private release keys stay on the
Mac where the owner signs, and only signatures leave it.

```mermaid
sequenceDiagram
    participant B as Build host (public keys)
    participant O as the Mac of Owner (release keys)
    B->>B: build and enrol the aarch64 kernel
    B->>O: enrolled kernel ELF, attestation root, trailer
    O->>O: sign-kernel --rollback-index N
    O->>B: kernel_signed.bin
    B->>B: embed the trailer, build boot.bin with the kernel
    B->>O: boot.bin
    O->>O: sign-kernel --boot-object
    O->>O: build the release installer
    O->>O: nonos-install-mac stage (no --dev-trust)
```

## 1. The kernel, on the build host

    make nonos-mk-arm
    nonos-stark-enroll kernel kernel.enrolled.elf \
        kernel_attest_root.bin kernel.zk_trailer.bin

Enrolment runs on a copy of the ELF, and that copy is what gets signed, so
the bytes the root measures are the bytes the stage is handed
(`mk/20-build.mk`, `nonos-mk-arm-esp`). The root, `kernel_attest_root.bin`,
is public.

## 2. Signing the kernel, on the owner Mac

    sign-kernel --key <release ed25519 seed> \
        --mldsa65-key <release mldsa65 seed> --mldsa65-pub <release mldsa65.pub> \
        --input kernel.enrolled.elf --output kernel_signed.bin \
        --rollback-index N --verify

`N` is the rollback index of the release. It is signed into the kernel under
both signatures, and stage 1 reads it
(`nonos-apple-stage1/src/kernel_check.rs`). Back on the build host,
`embed-trailer --input kernel_signed.bin --output kernel_attested.bin
--proof-file kernel.zk_trailer.bin` adds the self-attestation trailer.

## 3. boot.bin, on the build host

    make nonos-mk-apple-boot-object \
        NONOS_TRUST_ANCHOR_PUBKEY=<release ed25519.pub> \
        KERNEL_MLDSA65_PUB=<release mldsa65.pub> \
        ARM_KERNEL_ATTEST_ROOT_BIN=kernel_attest_root.bin \
        APPLE_ROLLBACK_FLOOR=N \
        APPLE_KERNEL=kernel_attested.bin

- `NONOS_TRUST_ANCHOR_PUBKEY` is the 32-byte raw Ed25519 public key. The
  target stops without it, so the build never falls back to a seed.
- `KERNEL_MLDSA65_PUB` is the key tools' envelope: `NONOSPK1`, the
  algorithm byte, a big-endian length, then the 1952-byte key, 1963 bytes
  in all (`tools/nonos-install-mac/src/dev_trust.rs`, `enveloped`). make
  hands it to the build of the stage as `NONOS_MLDSA65_PUBKEY`.
- `ARM_KERNEL_ATTEST_ROOT_BIN` is the root from step 1. Without it the
  stage `build.rs` stops: the stage has no development mode.
- `APPLE_ROLLBACK_FLOOR` is the lowest kernel rollback index the stage
  admits. Unset, the build stops (`nonos-apple-stage1/build.rs`). Its
  meaning is in [rollback.md](rollback.md).
- `APPLE_KERNEL` is the signed, attested kernel from step 2.

The target builds the raw stage (`nonos-mk-apple-stage1`), then
`tools/nonos-apple-boot-object` appends the kernel where the stage looks
for it: the raw image padded to its `__image_end` symbol, a header of
`NONOSKRN` and the length of the kernel, then the kernel
(`nonos-apple-stage1/src/carry.rs`). Before it appends the kernel, the
tool runs the checks of the stage (`kernel_check.rs`, mounted from the
the source of the stage) against the same keys and floor. It refuses a kernel
signed by other keys, one without a self-attestation trailer, and one
whose rollback index is below the floor. It then reads the whole object
back as the stage does, and prints its size and SHA-256. The result is
`target/apple-stage1/boot-object/boot.bin`.

`tests/carry.rs` in the tool holds these refusals, as well as a truncated
carry and bytes past the kernel. The two fuzz targets of the tool are the ELF
symbol reader and the read-back (`fuzz/targets.json`).

## 4. Signing boot.bin, on the owner Mac

    sign-kernel --boot-object --key <release ed25519 seed> \
        --mldsa65-key <release mldsa65 seed> --mldsa65-pub <release mldsa65.pub> \
        -i boot.bin -o boot.bin.sig

`--boot-object` signs the message of the installer over the object with both
keys, checks both signatures, and writes them alone to the output. It
refuses a rollback index: the object carries none, its kernel is signed
into the kernel
(`nonos-bootloader/tools/sign-kernel/src/boot_object_sign.rs`).

**A `boot.bin` built with scratch keys is never signed with the release
keys.** Its stage would admit kernels signed by keys that were never
release keys, and the release signature would vouch for it.

## 5. The release installer, on the owner Mac

    cd tools/nonos-install-mac
    NONOS_TRUST_ANCHOR_PUBKEY=<release ed25519.pub> \
    NONOS_MLDSA65_PUBKEY=<release mldsa65.pub> \
    SDKROOT=$(xcrun --sdk macosx26.5 --show-sdk-path) \
        cargo build --release

Built without features, it trusts the release keys alone and refuses
`--dev-trust` (`src/cli.rs`). Its build stops without both keys
(`build.rs`).

## 6. Placing the stage

    sudo target/release/nonos-install-mac stage --from <folder> \
        --sha256 <boot.bin SHA-256>

The folder holds `boot.bin` and `boot.bin.sig`. The installer checks the
SHA-256 and both signatures before it writes anything (`src/verify.rs`).
The NONOS volume and the macOS on it come first, and recoveryOS comes
after, as in steps 3, 4 and 6 of [install-a1-dev.md](install-a1-dev.md).

## Why the keys are split this way

Every artifact that crosses from the build host to the Mac is public or
is about to be signed. The release seeds are read only by `sign-kernel` on
the Mac, so a build host that is compromised can produce a bad `boot.bin`
but cannot sign it; the owner check of the SHA-256 before step 4 is
where a bad object is caught.
