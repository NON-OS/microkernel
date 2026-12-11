# Signing a release first stage for the Mac

This page is for the person who builds and signs a release of the first
stage (`boot.bin`) and the installer that places it on an Apple silicon
Mac. It lists what is built where, which keys each step reads, and the
order. The development path, with scratch keys, is
[install-a1-dev.md](install-a1-dev.md).

## Where each step runs

The build host holds only public material: the release Ed25519 public key
and the release ML-DSA-65 public key. The private release keys stay on the
Mac where the release signer signs, and only signatures leave it.

```mermaid
sequenceDiagram
    participant B as Build host (public keys)
    participant O as the Mac of Release signer (release keys)
    B->>B: build and enrol the aarch64 kernel
    B->>O: enrolled kernel ELF, attestation root, trailer
    O->>O: sign-kernel --rollback-index N
    O->>B: kernel_signed.bin
    B->>B: embed the trailer, build and enrol the stage
    B->>O: stage attestation root
    O->>O: sign the boot-root record (device policy key)
    O->>B: boot_root.approval
    B->>B: build boot.bin with the kernel, trailer and record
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

## 2. Signing the kernel, on the release signer Mac

    sign-kernel --key <release ed25519 seed> \
        --mldsa65-key <release mldsa65 seed> --mldsa65-pub <release mldsa65.pub> \
        --input kernel.enrolled.elf --output kernel_signed.bin \
        --rollback-index N --verify

`N` is the release rollback index. It is signed into the kernel under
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

Each of the five must be named, on the command line or in the environment,
and each file must exist; otherwise the target stops. It never falls back
to the defaults under the keys directory, whose make rules would generate a
key (`apple_named` in `mk/20-build.mk`).

- `NONOS_TRUST_ANCHOR_PUBKEY` is the 32-byte raw Ed25519 public key.
- `KERNEL_MLDSA65_PUB` is the key tools' envelope: `NONOSPK1`, the
  algorithm byte, a big-endian length, then the 1952-byte key, 1963 bytes
  in all (`tools/nonos-install-mac/src/dev_trust.rs`, `enveloped`). make
  hands it to the build of the stage as `NONOS_MLDSA65_PUBKEY`.
- `ARM_KERNEL_ATTEST_ROOT_BIN` is the 32-byte root from step 1. The stage
  is built against it, and its `build.rs` stops without one.
- `APPLE_ROLLBACK_FLOOR` is the lowest kernel rollback index the stage
  admits. Unset, the build stops (`nonos-apple-stage1/build.rs`). Its
  meaning is in [rollback.md](rollback.md).
- `APPLE_KERNEL` is the signed, attested kernel from step 2.

The target builds the raw stage (`nonos-mk-apple-stage1`), then
`tools/nonos-apple-boot-object` appends the kernel where the stage looks
for it: the raw image padded to its `__image_end` symbol, a header of
`NONOSKRN` and the kernel length, then the kernel
(`nonos-apple-stage1/src/carry.rs`).

Before it appends the kernel, the tool admits it as the stage does
(`nonos-apple-stage1/src/stage/admit.rs`), with the code of the stage itself mounted from
its source:

1. `kernel_check::signed`: the image format, the two signers' ids, and both
   signatures over the kernel BLAKE3 hash and rollback index.
2. `admitted::admit`: the rollback index against `APPLE_ROLLBACK_FLOOR`
   first, then the self-attestation trailer, whose Merkle path and STARK
   proof must hold under `ARM_KERNEL_ATTEST_ROOT_BIN`
   (`nonos-bootloader/src/kernel_verify/self_attest_check.rs`, the check
   the stage and the UEFI loader run against their baked-in root).

It then reads the whole object back as the stage does, and prints its size,
the kernel rollback index and the SHA-256 of the object. The result is
`target/apple-stage1/boot-object/boot.bin`.

**The evidence the kernel checks the stage against.** The kernel admits
the loader that started it before it trusts anything that loader handed
over. A UEFI loader is hashed by Authenticode; the stage cannot be, since
iBoot loads it raw and it relocates itself. So the stage measures itself
(`nonos-apple-stage1/src/stage/measure.rs`): SHA-256 under its own
domain over the image to `__load_end`, every relocated slot read as zero
(`nonos-boot-measure/src/apple_stage.rs`). It copies its `.data` aside
before any of it is written, hashes once the caches are on, and hands
the kernel the 32 bytes as handoff module kind 11. The kernel holds them
to the same STARK membership proof and signed boot-root record as a
UEFI loader (`gate::self_reported_measurement`).

`nonos-mk-apple-stage-evidence`, which the target runs after the stage
is built, enrols that measurement in a tree of its own:

    nonos-stark-enroll apple-stage1 <stage ELF> boot.bin \
        stage_attest_root.bin stage.zk_trailer.bin

The boot-root record for `stage_attest_root.bin` is signed with the
device policy key outside the build, and named to it as
`APPLE_BOOT_ROOT_APPROVAL` (by default boot_root_apple.approval in the
policy directory of the trust tree, once signed); its first 32 bytes
must be the root this build printed, or the target stops. The tool then
appends the trailer and the record after the kernel, each as a block of
a magic (`NONOSBTR`, `NONOSBRR`), a length and the bytes, eight-aligned
(`nonos-apple-stage1/src/carry_evidence.rs`), and prints the
measurement. The stage hands both over where iBoot loaded them, as
modules 5 and 6, and keeps them out of the memory the kernel may reuse.

Without a record the target stops: an object with no evidence boots to
the check of the stage and no further (`The bootloader could not be
checked`). `APPLE_NO_EVIDENCE=1` builds one anyway, for a lab run that
means to show that stop. The stage
measurement changes with every byte of the stage, its baked-in keys,
root and floor among them, so a new stage needs a new enrolment and a new
record.

`tests/carry.rs` in the tool builds objects from a real enrolment
(`tests/fixture`) and holds the refusals: a kernel signed by other keys, a
changed kernel byte, a missing trailer, a forged trailer, another root, an
index below the floor (refused before its proof is run), a truncated carry
and bytes past the kernel. The two fuzz targets of the tool are the ELF symbol
reader and the read-back (`fuzz/targets.json`).

**Reproducible outside the signatures.** Two builds of one commit, with the
same `SOURCE_DATE_EPOCH`, keys and enrolment, give the same `boot.bin`
except for the carried kernel ML-DSA-65 signature. ML-DSA-65 signs
hedged, with fresh randomness each time, as FIPS 204 recommends, so those
3,309 bytes differ from build to build, and the two signatures in `boot.bin.sig`
with them. Every other byte must match:

    python3 scripts/check_boot_object_repro.py A/boot.bin B/boot.bin
    python3 scripts/check_boot_object_repro.py A/boot.bin.sig B/boot.bin.sig

It masks only the ML-DSA-65 signature of a release signature blob
followed by the enrolment trailer or the image footer (and, in a `.sig`,
its Ed25519 signature too), and fails on any other differing byte, a
length that differs, or a blob in one build and not the other. Its
self-test runs in `nonos-ci/run-static-checks.sh`. The enrolment is an
input, not an output: its pad seed is drawn fresh on every enrolment, so a
reproduction reuses the root and trailer the first build was enrolled
with.

## 4. Signing boot.bin, on the release signer Mac

    sign-kernel --boot-object --key <release ed25519 seed> \
        --mldsa65-key <release mldsa65 seed> --mldsa65-pub <release mldsa65.pub> \
        -i boot.bin -o boot.bin.sig

`--boot-object` signs the installer message over the object with both
keys, checks both signatures, and writes them alone to the output. It
refuses a rollback index: the object carries none, its kernel is signed
into the kernel
(`nonos-bootloader/tools/sign-kernel/src/boot_object_sign.rs`).

**A `boot.bin` built with scratch keys is never signed with the release
keys.** Its stage would admit kernels signed by keys that were never
release keys, and the release signature would vouch for it.

## 5. The release installer, on the release signer Mac

    cd tools/nonos-install-mac
    NONOS_TRUST_ANCHOR_PUBKEY=<release ed25519.pub> \
    NONOS_MLDSA65_PUBKEY=<release mldsa65.pub> \
    SDKROOT=$(xcrun --sdk macosx26.5 --show-sdk-path) \
        cargo build --release

Built without features, it trusts the release keys alone and refuses
`--dev-trust` (`tools/nonos-install-mac/src/cli.rs`). Its build stops without both keys
(`tools/nonos-install-mac/build.rs`).

## 6. Placing the stage

    sudo target/release/nonos-install-mac stage --from <folder> \
        --sha256 <boot.bin SHA-256>

The folder holds `boot.bin` and `boot.bin.sig`. The installer checks the
SHA-256 and both signatures before it writes anything (`tools/nonos-install-mac/src/verify.rs`).
The NONOS volume and the macOS on it come first, and recoveryOS comes
after, as in steps 3, 4 and 6 of [install-a1-dev.md](install-a1-dev.md).

## Why the keys are split this way

Every artifact that crosses from the build host to the Mac is public or
is about to be signed. The release seeds are read only by `sign-kernel` on
the Mac, so a build host that is compromised can produce a bad `boot.bin`
but cannot sign it; the release signer check of the SHA-256 before step 4 is
where a bad object is caught.
