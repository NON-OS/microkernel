# Installing with the partition build on the M5

This page is for the person installing NØNOS on a MacBook Air M5 with the
the partition build of the installer. That build does what the development install
([install-a1-dev.md](install-a1-dev.md)) does, and adds the NONOS boot,
store, plan and data areas as raw GPT partitions beside macOS. It is the procedure,
step by step, and what to do when a step stops. Paths in parentheses are
under `tools/nonos-install-mac/`.

## What changes on the Mac

`partition` shrinks the macOS APFS container with `diskutil apfs
resizeContainer` and adds four partitions after it: the boot area, 4 GiB,
the store, 1 GiB, the plan, 8 MiB, and the data area, 128 GiB
([`size`](../../tools/nonos-install-mac/src/area.rs#L39 "size"); [`flow_partition.rs:103`](../../tools/nonos-install-mac/src/flow_partition.rs#L103 "resizeContainer")). macOS keeps at least 60 GB free
([`MIN_FREE`](../../tools/nonos-install-mac/src/guard.rs#L15 "MIN_FREE")). No volume is erased or formatted. `uninstall` erases exactly the recorded
partitions and grows the macOS container back to the size recorded before
the shrink ([`remove_partitions`](../../tools/nonos-install-mac/src/flow_unpartition.rs#L57 "remove_partitions")).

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
    I->>D: addPartition store, plan, data area
    I->>I: record each UUID as it exists
    P->>I: uninstall
    I->>D: eraseVolume free free (the last area first)
    I->>D: apfs resizeContainer <store> 0
```

## Before starting

- **A Time Machine backup completed today or yesterday**, by the Mac
  local time. `partition` reads `tmutil latestbackup` and stops without one
  ([`fresh_backup`](../../tools/nonos-install-mac/src/disks.rs#L92 "fresh_backup")). It also stops while a backup is running
  (`tmutil status`, [`backup_idle`](../../tools/nonos-install-mac/src/preflight.rs#L22 "backup_idle")).
- **The charger plugged in.** `partition` stops unless `pmset -g batt`
  says `Now drawing from 'AC Power'` ([`on_ac`](../../tools/nonos-install-mac/src/preflight.rs#L16 "on_ac")).
- **FileVault settled.** Run `fdesetup status`. `FileVault is On.` or
  `FileVault is Off.` is fine. If it says encryption or decryption is in
  progress, wait until it ends: `partition` stops while any volume of
  the macOS container is locked or converting ([`flow_partition.rs:58`](../../tools/nonos-install-mac/src/flow_partition.rs#L58 "converting")).
- **macOS alone on the internal SSD**, as a new Mac has it. `partition`
  changes only the layout of Apple and stops beside anything else
  ([`not_apple`](../../tools/nonos-install-mac/src/layout.rs#L20 "not_apple")).
- At least 203 GB free in macOS: the four areas (142.8 GB) and the 60 GB that must
  stay free.

## Parts

- [The three steps: the installer, the NONOS volume, the areas](install-partition-steps.md)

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
| `Refused(AlreadyThere(..))` | The NONOS partition named has no record: erase it with the command the stop prints ([`flow_partition.rs:80`](../../tools/nonos-install-mac/src/flow_partition.rs#L80 "AlreadyThere")). If it names the record instead, run `uninstall` first |

A stop after the resize says so and prints how to restore macOS. Running
`uninstall` restores it in every such case, including a run cut off by a
power loss between adding an area and recording it, or between the two
copies of the record ([`adopt_unrecorded`](../../tools/nonos-install-mac/src/flow_unrecorded.rs#L18 "adopt_unrecorded"), [`ahead`](../../tools/nonos-install-mac/src/records.rs#L62 "ahead")).
The exception is a stop that says to restore it by hand: run the commands it prints.

## Removing it

From the default macOS, with the same partition build:

    sudo target/release/nonos-install-mac uninstall

It erases the areas, the last first, each found again by its GPT
UUID and only while it still follows the macOS store directly, then runs
`diskutil apfs resizeContainer <store> 0` and checks the store is back to
its recorded size ([`flow_unpartition.rs:83-88`](../../tools/nonos-install-mac/src/flow_unpartition.rs#L83-L88 "eraseVolume")). It also removes the NONOS volume group, as in
[install-a1-dev.md](install-a1-dev.md). A build without the partition
feature refuses a record that names partitions
([`Refused(PartitionsNeedTheirBuild)`](../../tools/nonos-install-mac/src/flow_uninstall.rs#L23 "partition")), so the areas are never left behind
by the wrong build.
