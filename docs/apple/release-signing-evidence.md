# Signing a release first stage: the evidence and steps 4 to 6

This page covers the evidence the kernel checks the stage against,
reproducing `boot.bin`, and the signing and placing steps that follow.

**The evidence the kernel checks the stage against.** The kernel admits
the loader that started it before it trusts anything that loader handed
over. A UEFI loader is hashed by Authenticode; the stage cannot be, since
iBoot loads it raw and it relocates itself. So the stage measures itself
([`stage/measure.rs:19`](../../nonos-apple-stage1/src/stage/measure.rs#L19 "__load_end")): SHA-256 under its own
domain over the image to `__load_end`, every relocated slot read as zero
([`apple_stage.rs:43`](../../nonos-boot-measure/src/apple_stage.rs#L43 "apple_stage1")). It copies its `.data` aside
before any of it is written, hashes once the caches are on, and hands
the kernel the 32 bytes as handoff module kind 11
([`loader_measurement.rs:24`](../../src/boot/handoff/types/loader_measurement.rs#L24 "MODULE_KIND_LOADER_MEASUREMENT")). The kernel holds them
to the same STARK membership proof and signed boot-root record as a
UEFI loader ([`self_reported_measurement`](../../nonos-boot-measure/src/gate/verdict.rs#L90 "self_reported_measurement")).

[`nonos-mk-apple-stage-evidence`](../../mk/20-build.mk#L1920 "nonos-mk-apple-stage-evidence"), which the target runs after the stage
is built, enrols that measurement in a tree of its own:

    nonos-stark-enroll apple-stage1 <stage ELF> boot.bin \
        stage_attest_root.bin stage.zk_trailer.bin

The boot-root record for `stage_attest_root.bin` is signed with the
device policy key outside the build, and named to it as
`APPLE_BOOT_ROOT_APPROVAL` (by default boot_root_apple.approval in the
policy directory of the trust tree, once signed,
[`mk/20-build.mk:1917`](../../mk/20-build.mk#L1917 "APPLE_BOOT_ROOT_APPROVAL")); its first 32 bytes
must be the root this build printed, or the target stops. The tool then
appends the trailer and the record after the kernel, each as a block of
a magic (`NONOSBTR`, `NONOSBRR`), a length and the bytes, eight-aligned
([`carry_evidence.rs:30`](../../nonos-apple-stage1/src/carry_evidence.rs#L30 "TRAILER")), and prints the
measurement. The stage hands both over where iBoot loaded them, as
modules 5 and 6 ([`boot_evidence.rs:26`](../../src/boot/handoff/types/boot_evidence.rs#L26 "MODULE_KIND_BOOT_TRAILER")), and keeps them out of the memory the kernel may reuse.

Without a record the target stops: an object with no evidence boots to
the check of the stage and no further (`The bootloader could not be
checked`). `APPLE_NO_EVIDENCE=1` builds one anyway
([`mk/20-build.mk:1898`](../../mk/20-build.mk#L1898 "APPLE_NO_EVIDENCE")), for a lab run that
means to show that stop. The stage
measurement changes with every byte of the stage, its baked-in keys,
root and floor among them, so a new stage needs a new enrolment and a new
record.

[`tests/carry.rs`](../../tools/nonos-apple-boot-object/tests/carry.rs#L33 "the_stage_reads_what_compose_writes") in the tool builds objects from a real enrolment
(`tests/fixture`) and holds the refusals: a kernel signed by other keys, a
changed kernel byte, a missing trailer, a forged trailer, another root, an
index below the floor (refused before its proof is run), a truncated carry
and bytes past the kernel. The two fuzz targets of the tool are the ELF symbol
reader and the read-back (the repository [`fuzz/targets.json`](../../fuzz/targets.json)).

**Reproducible outside the signatures.** Two builds of one commit, with the
same `SOURCE_DATE_EPOCH`, keys and enrolment, give the same `boot.bin`
except for the carried kernel ML-DSA-65 signature. ML-DSA-65 signs
hedged, with fresh randomness each time, as FIPS 204 recommends, so those
3,309 bytes ([`SIG_LEN`](../../nonos-mldsa65/src/api.rs#L29 "SIG_LEN")) differ from build to build, and the two signatures in `boot.bin.sig`
with them. Every other byte must match:

    python3 scripts/check_boot_object_repro.py A/boot.bin B/boot.bin
    python3 scripts/check_boot_object_repro.py A/boot.bin.sig B/boot.bin.sig

It masks only the ML-DSA-65 signature of a release signature blob
followed by the enrolment trailer or the image footer (and, in a `.sig`,
its Ed25519 signature too), and fails on any other differing byte, a
length that differs, or a blob in one build and not the other. Its
self-test runs in [`run-static-checks.sh:5247`](../../nonos-ci/run-static-checks.sh#L5247 "check_boot_object_repro"). The enrolment is an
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
([`boot_object_sign.rs:37`](../../nonos-bootloader/tools/sign-kernel/src/boot_object_sign.rs#L37 "rollback_index")).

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
`--dev-trust` ([`cli.rs:42`](../../tools/nonos-install-mac/src/cli.rs#L42 "dev-trust")). Its build stops without both keys
([`build.rs:44`](../../tools/nonos-install-mac/build.rs#L44 "NONOS_MLDSA65_PUBKEY")).

## 6. Placing the stage

    sudo target/release/nonos-install-mac stage --from <folder> \
        --sha256 <boot.bin SHA-256>

The folder holds `boot.bin` and `boot.bin.sig`. The installer checks the
SHA-256 and both signatures before it writes anything
([`verify.rs:80`](../../tools/nonos-install-mac/src/verify.rs#L80 "check")).
The NONOS volume and the macOS on it come first, and recoveryOS comes
after, as in steps 3, 4 and 6 of [install-a1-dev.md](install-a1-dev.md).
