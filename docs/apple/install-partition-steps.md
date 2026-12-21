# Installing with the partition build: the steps

This page covers the three steps of the partition install, from building the
installer to adding the boot and data areas.

## 1. Build the installer, on the Mac

With the source unpacked as in [install-a1-dev.md](install-a1-dev.md),
step 2, and `A1` naming the folder with the public keys:

    cd ~/nonos/tools/nonos-install-mac
    NONOS_TRUST_ANCHOR_PUBKEY="$A1/ed25519.pub" \
    NONOS_MLDSA65_PUBKEY="$A1/mldsa65.pub" \
    SDKROOT=$(xcrun --sdk macosx26.5 --show-sdk-path) \
    RUSTFLAGS="--cfg release_partition_reviewed" \
        cargo build --release --features partition,dev-trust

Without the `RUSTFLAGS` line the build stops at compile time: the flag is
the sign-off that the partition code was reviewed ([`main.rs:56`](../../tools/nonos-install-mac/src/main.rs#L56 "release_partition_reviewed")). Drop
`dev-trust` when `boot.bin` is signed with the release keys
([release-signing.md](release-signing.md)).

## 2. The NONOS volume, macOS on it, and the stage

These are steps 3 to 6 of [install-a1-dev.md](install-a1-dev.md), with
the same prompts:

    sudo target/release/nonos-install-mac prepare
    # recoveryOS: Reinstall macOS onto the disk NONOS
    sudo target/release/nonos-install-mac stage --from "$A1" \
        --sha256 <boot.bin SHA-256> --dev-trust "$A1"
    # NONOS recoveryOS (1TR), Terminal:
    sh "/Volumes/NONOS - Data/nonos-install/recovery.sh"

## 3. Add the boot area and the data area

From the default macOS, with the charger in:

    sudo target/release/nonos-install-mac partition

It prints each `diskutil` command before it runs it, and ends with the boot
area device and GPT UUID. Note them, and keep
`~/Library/Logs/nonos-install-mac.log`. Then check:

    diskutil list disk0

It must show, in order, `Apple_APFS_ISC`, `Apple_APFS` (macOS, smaller by
about 132 GiB), the boot area and the data area (shown by their type
GUIDs, `E50AD0D6-…` and `183E2CB4-…`, [`disks.rs:17`](../../tools/nonos-install-mac/src/disks.rs#L17 "BOOT_TYPE")), then
`Apple_APFS_Recovery` ([`layout.rs:16`](../../tools/nonos-install-mac/src/layout.rs#L16 "RECOVERY")).
