# Installing with the partition build on the M5

This page is for the person installing NØNOS on a MacBook Air M5 with the
the partition build of the installer. That build does what the development install
([install-a1-dev.md](install-a1-dev.md)) does, and adds the NONOS boot area
and data area as raw GPT partitions beside macOS. It is the procedure,
step by step, and what to do when a step stops. Paths in parentheses are
under `tools/nonos-install-mac/`.

## What changes on the Mac

`partition` shrinks the macOS APFS container with `diskutil apfs
resizeContainer` and adds two partitions after it: the boot area, 4 GiB,
and the data area, 128 GiB ([`BOOT_SIZE`](../../tools/nonos-install-mac/src/disks.rs#L21 "BOOT_SIZE"), [`DATA_SIZE`](../../tools/nonos-install-mac/src/disks.rs#L24 "DATA_SIZE");
[`flow_partition.rs:102`](../../tools/nonos-install-mac/src/flow_partition.rs#L102 "resizeContainer")). macOS keeps at least 60 GB free
([`MIN_FREE`](../../tools/nonos-install-mac/src/guard.rs#L15 "MIN_FREE")). No volume is erased or formatted. `uninstall` erases exactly the two recorded
partitions and grows the macOS container back to the size recorded before
the shrink ([`remove_partitions`](../../tools/nonos-install-mac/src/flow_unpartition.rs#L50 "remove_partitions")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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
  ([`fresh_backup`](../../tools/nonos-install-mac/src/disks.rs#L102 "fresh_backup")). It also stops while a backup is running
  (`tmutil status`, [`backup_idle`](../../tools/nonos-install-mac/src/preflight.rs#L22 "backup_idle")).
- **The charger plugged in.** `partition` stops unless `pmset -g batt`
  says `Now drawing from 'AC Power'` ([`on_ac`](../../tools/nonos-install-mac/src/preflight.rs#L16 "on_ac")).
- **FileVault settled.** Run `fdesetup status`. `FileVault is On.` or
  `FileVault is Off.` is fine. If it says encryption or decryption is in
  progress, wait until it ends: `partition` stops while any volume of
  the macOS container is locked or converting ([`flow_partition.rs:57`](../../tools/nonos-install-mac/src/flow_partition.rs#L57 "converting")).
- **macOS alone on the internal SSD**, as a new Mac has it. `partition`
  changes only the layout of Apple and stops beside anything else
  ([`not_apple`](../../tools/nonos-install-mac/src/layout.rs#L20 "not_apple")).
- At least 202 GB free in macOS: the two areas (141.7 GB) and the 60 GB that must
  stay free.

## Parts

- [The three steps: the installer, the NONOS volume, the boot and data areas](install-partition-steps.md)

## When a step stops

`partition` ends a stop with `stopped: <reason>` and changes nothing after
the step named. Every refusal below comes before anything is written
([`Refusal`](../../tools/nonos-install-mac/src/guard.rs#L18 "Refusal")).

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
power loss between adding an area and recording it ([`adopt_unrecorded`](../../tools/nonos-install-mac/src/flow_unrecorded.rs#L16 "adopt_unrecorded")).

## Removing it

From the default macOS, with the same partition build:

    sudo target/release/nonos-install-mac uninstall

It erases the data area, then the boot area, each found again by its GPT
UUID and only while it still follows the macOS store directly, then runs
`diskutil apfs resizeContainer <store> 0` and checks the store is back to
its recorded size ([`flow_unpartition.rs:77-82`](../../tools/nonos-install-mac/src/flow_unpartition.rs#L77-L82 "eraseVolume")). It also removes the NONOS volume group, as in
[install-a1-dev.md](install-a1-dev.md). A build without the partition
feature refuses a record that names partitions
([`Refused(PartitionsNeedTheirBuild)`](../../tools/nonos-install-mac/src/flow_uninstall.rs#L23 "partition")), so the areas are never left behind
by the wrong build.
