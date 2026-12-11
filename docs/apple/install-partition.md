# Installing with the partition build on the M5

This page is for the person installing NØNOS on a MacBook Air M5 with the
the partition build of the installer. That build does what the development install
([install-a1-dev.md](install-a1-dev.md)) does, and adds the NONOS boot area
and data area as raw GPT partitions beside macOS. It is the procedure,
step by step, and what to do when a step stops. Paths in parentheses are
under `tools/nonos-install-mac/`.

## What changes on the Mac

`partition` shrinks the APFS container of macOS with `diskutil apfs
resizeContainer` and adds two partitions after it: the boot area, 4 GiB,
and the data area, 128 GiB (`BOOT_SIZE`, `DATA_SIZE` in `tools/nonos-install-mac/src/disks.rs`).
macOS keeps at least 60 GB free (`MIN_FREE` in `tools/nonos-install-mac/src/guard.rs`). No volume
is erased or formatted. `uninstall` erases exactly the two recorded
partitions and grows the container of macOS back to the size recorded before
the shrink (`tools/nonos-install-mac/src/flow_unpartition.rs`).

```mermaid
sequenceDiagram
    participant P as Person
    participant I as Installer (macOS)
    participant D as diskutil
    P->>I: partition (charger in, backup done)
    I->>I: preflight: AC power, no backup running, layout, FileVault state
    I->>I: record the store UUID and size
    I->>D: apfs resizeContainer <store> <bytes>B
    I->>D: addPartition boot area, 4 GiB
    I->>I: record the boot area UUID
    I->>D: addPartition data area, 128 GiB
    I->>I: record the data area UUID
    P->>I: uninstall
    I->>D: eraseVolume free free (data, then boot)
    I->>D: apfs resizeContainer <store> 0
```

## Before starting

- **A Time Machine backup completed today or yesterday**, by the Mac
  local time. `partition` reads `tmutil latestbackup` and stops without one
  (`tools/nonos-install-mac/src/disks.rs`, `fresh_backup`). It also stops while a backup is running
  (`tmutil status`, `tools/nonos-install-mac/src/preflight.rs`).
- **The charger plugged in.** `partition` stops unless `pmset -g batt`
  says `Now drawing from 'AC Power'` (`tools/nonos-install-mac/src/preflight.rs`).
- **FileVault settled.** Run `fdesetup status`. `FileVault is On.` or
  `FileVault is Off.` is fine. If it says encryption or decryption is in
  progress, wait until it ends: `partition` stops while any volume of
  The macOS container is locked or converting (`tools/nonos-install-mac/src/flow_partition.rs`).
- **macOS alone on the internal SSD**, as a new Mac has it. `partition`
  changes only the layout of Apple and stops beside anything else
  (`tools/nonos-install-mac/src/layout.rs`).
- At least 202 GB free in macOS: the two areas (141.7 GB) and the 60 GB that must
  stay free.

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
the sign-off that the partition code was reviewed (`tools/nonos-install-mac/src/main.rs`). Drop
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
area device and GPT UUID. Photograph the terminal, and keep
`~/Library/Logs/nonos-install-mac.log`. Then check:

    diskutil list disk0

It must show, in order, `Apple_APFS_ISC`, `Apple_APFS` (macOS, smaller by
about 132 GiB), the boot area and the data area (shown by their type
GUIDs, `E50AD0D6-…` and `183E2CB4-…`), then `Apple_APFS_Recovery`.

## When a step stops

`partition` ends a stop with `stopped: <reason>` and changes nothing after
the step named. Every refusal below comes before anything is written.

| Reason | What to do |
|---|---|
| `Refused(NoBackup)` | Let Time Machine complete a backup, then run again |
| `Refused(OnBattery)` | Plug in the charger |
| `Refused(BackupRunning)` | Wait for the backup to end |
| `Refused(Encrypting(..))` | Wait for `fdesetup status` to settle; unlock the volume named |
| `Refused(NotInternal(..))` | Start up from the internal SSD |
| `Refused(NotAppleLayout(..))` | The SSD holds more than macOS: not supported |
| `Refused(TooLittleFree { .. })` | Free space in macOS |
| `Refused(StoreMoved(..))` | Something changed the disk during the run; run again |
| `Refused(ShrunkAlready(..))` | Run `uninstall` first |

A stop after the resize says so and prints how to restore macOS. Running
`uninstall` restores it in every such case, including a run cut off by a
power loss between adding an area and recording it (`tools/nonos-install-mac/src/flow_unrecorded.rs`).

## Removing it

From the default macOS, with the same partition build:

    sudo target/release/nonos-install-mac uninstall

It erases the data area, then the boot area, each found again by its GPT
UUID and only while it still follows the store of macOS directly, then runs
`diskutil apfs resizeContainer <store> 0` and checks the store is back to
its recorded size. It also removes the NONOS volume group, as in
[install-a1-dev.md](install-a1-dev.md). A build without the partition
feature refuses a record that names partitions
(`Refused(PartitionsNeedTheirBuild)`), so the areas are never left behind
by the wrong build.
