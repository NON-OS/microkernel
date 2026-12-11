# nonos-install-mac: design

This page is for someone changing the installer or checking a claim about
what it can touch. It describes how each command decides what to act on.
File names are under `tools/nonos-install-mac/src/`; the tests named are in
`src/tests/` and run on `diskutil` output recorded on the reference M5.

## macOS group, read first

Every command starts by reading the volume group macOS is running from
(`flow.rs`, `running`). From macOS 11 the root is the System volume
sealed snapshot, which `diskutil info /` may give with no group; the
the parent volume of snapshot is then asked (`snapshot_parent`). Which volume
belongs to which group comes from `diskutil apfs listVolumeGroups`
(`apfs_groups.rs`), the one listing that says so. That group is refused by
every decision below, and `prepare` and `partition` hold a view of it (each
volume device, UUID, role and name) unchanged across their changes
(`default_view`), stopping with `DefaultChanged` if it reads differently.

## Commands

```mermaid
stateDiagram-v2
    [*] --> Prepared: prepare (volume recorded)
    Prepared --> Installed: macOS installed onto NONOS (recoveryOS)
    Installed --> Staged: stage (group recorded, files written)
    Staged --> Registered: recovery.sh in 1TR
    Prepared --> [*]: uninstall
    Staged --> [*]: uninstall
    Registered --> [*]: uninstall
```

- **prepare** (`flow_prepare.rs`, `guard.rs::plan_add`) adds the volume
  only when no volume named `NONOS` exists, Time Machine names a completed
  backup (or the person waives it), and at least 60 GB stays free. It
  records the added volume by the UUID that appeared, not by name.
- **stage** (`flow_stage.rs`) checks `boot.bin` first (`verify.rs`): its
  SHA-256 against the one given, then both signatures, Ed25519 and
  ML-DSA-65, over `NONOS:APPLE:BOOT-OBJECT:v1\0`, the length and the
  SHA-256 (`boot_object.rs`). Both must hold. It then takes `NONOS` and
  `NONOS - Data` only if the recorded volume is one of them, their group
  is not macOS (`nonos_group`) and both are in the same group. It writes
  only onto that data volume: before each write, the folder held open is
  checked to be on the device of that volume with `fstatfs`
  (`files.rs::write_on`), so a volume mounted over the folder is refused
  (`m5_tests.rs`).
- **recovery.sh** (`recovery.rs`) runs in 1TR. Before `bputil` it checks
  that `bputil -d` reports a paired one true recoveryOS, that each volume
  UUID it names has NONOS group and name, and that `boot.bin` still has
  the verified SHA-256. Before `kmutil` it checks the system volume again.
  An exit trap copies its log beside `boot.bin`. A stop after `bputil`
  prints the policy and the command that finishes or undoes the step.
- **uninstall** (`flow_uninstall.rs`, `guard.rs::plan_remove`) removes the
  recorded group whole, or the recorded volume alone before macOS was
  installed onto it. It refuses the group of macOS, and a group holding any
  volume not named `NONOS` or `NONOS - Data`, or in a shared role. A
  recorded group or volume already gone counts as removed. It never
  selects by name.

## Files and the record

Every path is walked from `/` one component at a time with
`openat(O_NOFOLLOW | O_DIRECTORY)`, each step relative to the folder the
last opened, so no symbolic link is followed and no check races its use
(`files_at.rs`). A write creates a new file exclusively beside the target,
syncs it (`F_FULLFSYNC` on macOS), renames it over the target and syncs the
folder (`files.rs`). Folders made in the home of the person are theirs, mode
0700; the person is `SUDO_UID` and `SUDO_GID`.

The install record (`record.rs`) is kept twice: in the Library of the person,
and as the copy of the root at `/private/var/db/nonos-install/install-record.txt`,
mode 0600 (`records.rs`). Each update writes the copy of the root first. Every
command acts only when both copies exist and are the same record, or
neither does. `uninstall --adopt-user-record` checks the person copy
against the disk before writing root (`adopt.rs`).

## The partition build

`partition` (`flow_partition.rs`) shrinks the container of macOS with `diskutil
apfs resizeContainer` and adds two raw GPT partitions after it: the boot
area, 4 GiB, and the data area, 128 GiB (`BOOT_SIZE` and `DATA_SIZE` in
`disks.rs`). Both sizes are fixed; neither is taken from the command line.
It refuses without a backup completed today or
yesterday by the local time of the Mac, with less than 60 GB left free, when the
record already names a store, or beside a NONOS-type partition no record
names. It also refuses when macOS runs from anything but the internal
storage (`Internal`, not `RemovableMediaOrExternalDevice`, in `diskutil
info /`), and while any volume of the container of macOS is locked or FileVault
is being turned on or off in it (`Locked`, `CryptoMigrationOn` in `diskutil
apfs list`). FileVault on and finished, as on the recorded M5, is allowed.
It changes only the layout of Apple (`layout.rs`): the disk of the store holds
the iSC container, macOS container and the Recovery container in that
order and nothing else, and the container of macOS lives on that one store and
spans all of it. The partitions of Another system, space already carved out, or
a container on several stores are refused before anything changes.
A partition it adds is looked for only on the disk of the store, and more
than one new partition of the type there stops the run.

Before it writes anything it also asks the Mac (`preflight.rs`): `pmset -g
batt` must say `Now drawing from 'AC Power'`, so a flat battery cannot stop
a resize halfway; `tmutil status` must say `Running = 0;`, so no backup is
being written while the container shrinks; and each volume `Locked` and
`CryptoMigrationOn` must be present, a missing key counting as locked. Last,
the store is read again by its GPT UUID and must still have the device name
and size the resize will be given. The store GPT UUID and size are recorded before the shrink, and
each area as soon as it exists. After any stop it reads the disk again and
records every NONOS-type partition on the disk of the store (`flow_areas.rs`,
`settle`).

The half of Uninstall (`flow_unpartition.rs`) reads the partition list again
before each erase, finds each area by its GPT UUID, and erases only while
the recorded areas follow the store directly with nothing between. A run
of `partition` cut off between adding an area and recording it leaves an
area no line names; with the store on record, a boot-type partition
directly after the store and a data-type one directly after that can only
be that run, so uninstall takes each into the empty slot of the record
and removes it (`flow_unrecorded.rs`). A partition of the type anywhere
else is never taken.
`diskutil` renumbers slices on every add and erase, so a device name read
earlier is never used. It then grows the store back and compares its size
with the size recorded before the shrink.

## Why

- **A second macOS installation, not a raw partition, for the stage.**
  The boot policy of Apple is per installation, and a custom boot object is
  registered against one. A second installation keeps the policy of macOS
  at Full Security.
- **A raw partition for the boot area.** The SSD encrypts APFS volumes
  with keys only macOS holds, so a kernel the stage loads from disk has to
  be on a raw GPT partition. The read path of the stage from it is not yet built
  ([the roadmap](../../roadmap/apple.md), row 0).
- **Two copies of the record.** `uninstall` runs `diskutil` as root on
  what the record names, and the copy of the person is writable by their
  account.
