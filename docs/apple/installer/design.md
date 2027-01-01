# nonos-install-mac: design

This page is for someone changing the installer or checking a claim about
what it can touch. It describes how each command decides what to act on.
File names are under `tools/nonos-install-mac/src/`; the tests named are in
`src/tests/` and run on `diskutil` output recorded on the reference M5.

## macOS group, read first

Every command that changes a disk first reads the volume group macOS is running from
([`running`](../../../tools/nonos-install-mac/src/flow.rs#L41 "running")). From macOS 11 the root is the System volume
sealed snapshot, which `diskutil info /` may give with no group; the
parent volume of the snapshot is then asked ([`snapshot_parent`](../../../tools/nonos-install-mac/src/flow.rs#L59 "snapshot_parent")). Which volume
belongs to which group comes from `diskutil apfs listVolumeGroups`
([`apfs_groups.rs`](../../../tools/nonos-install-mac/src/apfs_groups.rs#L22 "members")), the one listing that says so. That group is refused by
every decision below, and `prepare` and `partition` hold a view of it (each
volume device, UUID, role and name) unchanged across their changes
([`default_view`](../../../tools/nonos-install-mac/src/flow.rs#L99 "default_view")), stopping with `DefaultChanged` if it reads differently
([`flow_prepare.rs:68`](../../../tools/nonos-install-mac/src/flow_prepare.rs#L68 "DefaultChanged")).

## Commands

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
stateDiagram-v2
    [*] --> Prepared: prepare (volume recorded)
    Prepared --> Installed: macOS installed onto NONOS (recoveryOS)
    Installed --> Staged: stage (group recorded, files written)
    Staged --> Registered: recovery.sh in 1TR
    Prepared --> [*]: uninstall
    Staged --> [*]: uninstall
    Registered --> [*]: uninstall
```

- **prepare** ([`flow_prepare.rs`](../../../tools/nonos-install-mac/src/flow_prepare.rs#L14 "prepare"), [`guard.rs::plan_add`](../../../tools/nonos-install-mac/src/guard.rs#L78 "plan_add")) adds the volume
  only when no volume named `NONOS` exists, Time Machine names a completed
  backup (or the person waives it), and at least 60 GB is free. It
  records the added volume by the UUID that appeared, not by name.
- **stage** ([`flow_stage.rs`](../../../tools/nonos-install-mac/src/flow_stage.rs#L70 "check")) checks `boot.bin` first ([`verify.rs`](../../../tools/nonos-install-mac/src/verify.rs#L80 "check")): its
  SHA-256 against the one given, then both signatures, Ed25519 and
  ML-DSA-65, over `NONOS:APPLE:BOOT-OBJECT:v1\0`, the length and the
  SHA-256 ([`boot_object.rs`](../../../tools/nonos-install-mac/src/boot_object.rs#L11 "DOMAIN")). Both must hold. It then takes `NONOS` and
  `NONOS - Data` only if the recorded volume is one of them, their group
  is not the macOS ([`nonos_group`](../../../tools/nonos-install-mac/src/guard.rs#L101 "nonos_group")) and both are in the same group. It writes
  only onto that data volume: before each write, the folder held open is
  checked to be on that volume device with `fstatfs`
  ([`files.rs::write_on`](../../../tools/nonos-install-mac/src/files.rs#L45 "write_on")), so a volume mounted over the folder is refused
  ([`m5_tests.rs:188`](../../../tools/nonos-install-mac/src/tests/m5_tests.rs#L188 "a_volume_mounted_over_the_staging_folder_is_never_written")).
- **recovery.sh** ([`recovery.rs`](../../../tools/nonos-install-mac/src/recovery.rs#L89 "Paired")) runs in 1TR. Before `bputil` it checks
  that `bputil -d` reports a paired one true recoveryOS, that each volume
  UUID it names has NONOS group and name, and that the object it
  registers (`stage1.macho` on M4-class and later, else `boot.bin`) still has
  the SHA-256 the installer recorded. Before `kmutil` it checks the system volume again.
  An exit trap copies its log beside `boot.bin` ([`recovery.rs:85`](../../../tools/nonos-install-mac/src/recovery.rs#L85 "trap")). A stop after `bputil`
  prints the policy and the command that finishes or undoes the step.
- **uninstall** ([`flow_uninstall.rs`](../../../tools/nonos-install-mac/src/flow_uninstall.rs#L15 "uninstall"), [`guard.rs::plan_remove`](../../../tools/nonos-install-mac/src/guard.rs#L130 "plan_remove")) removes the
  recorded group whole, or the recorded volume alone before macOS was
  installed onto it. It refuses the macOS group, and a group holding any
  volume not named `NONOS` or `NONOS - Data`, or in a shared role
  ([`guard.rs:169`](../../../tools/nonos-install-mac/src/guard.rs#L169 "SHARED")). A
  recorded group or volume already gone counts as removed; a group gone
  while the recorded volume is still there does not ([`guard.rs:140`](../../../tools/nonos-install-mac/src/guard.rs#L140 "alone")). It never
  selects by name.

## Files and the record

Every path it writes, and every record or file of macOS it reads, is walked from `/` one component at a time with
`openat(O_NOFOLLOW | O_DIRECTORY)`, each step relative to the folder the
last opened, so no symbolic link is followed and no check races its use
([`files_at.rs`](../../../tools/nonos-install-mac/src/files_at.rs#L14 "O_NOFOLLOW")). A write creates a new file exclusively beside the target,
syncs it (`F_FULLFSYNC` on macOS), renames it over the target and syncs the
folder ([`files.rs`](../../../tools/nonos-install-mac/src/files.rs#L49 "write_in")). The folders given as `--from` and `--dev-trust` are read as they are named.
Folders made in the home of the person are theirs, mode
0700; the person is `SUDO_UID` and `SUDO_GID` ([`files_at.rs:21`](../../../tools/nonos-install-mac/src/files_at.rs#L21 "SUDO_UID")).

The install record ([`record.rs`](../../../tools/nonos-install-mac/src/record.rs#L12 "Record")) is kept twice: in the Library of the person,
and as the copy of the root at `/private/var/db/nonos-install/install-record.txt`,
mode 0600 ([`records.rs`](../../../tools/nonos-install-mac/src/records.rs#L4 "ROOT_RECORD")). Each update writes the copy of the root first
([`records.rs:74`](../../../tools/nonos-install-mac/src/records.rs#L74 "write_private")) and, where the other cannot be
written, puts it back as it was. Every
command acts only when both copies exist and are the same record, or
neither does, with one exception: a run killed between the two writes leaves
the copy of the root ahead, and while that copy holds every line of the other
it is the record ([`ahead`](../../../tools/nonos-install-mac/src/records.rs#L62 "ahead")). `uninstall --adopt-user-record` checks the copy of the person
against the disk before writing root ([`adopt.rs`](../../../tools/nonos-install-mac/src/adopt.rs#L23 "adopt")).
Where the person has none or an empty one, it checks the copy of the root the
same way and writes it as theirs ([`adopt.rs:28`](../../../tools/nonos-install-mac/src/adopt.rs#L28 "alone")).

## Parts

- [The partition build](design-partition.md)

## Why

- **A second macOS installation, not a raw partition, for the stage.**
  The Apple boot policy is per installation, and a custom boot object is
  registered against one. A second installation keeps the macOS own policy
  at Full Security.
- **A raw partition for the boot area.** The SSD encrypts APFS volumes
  with keys only macOS holds, so a kernel the stage loads from disk has to
  be on a raw GPT partition. The read path of the stage from it is not yet built
  ([the roadmap](../../roadmap/apple.md), row 0).
- **Two copies of the record.** `uninstall` runs `diskutil` as root on
  what the record names, and the copy of the person is writable by their
  account.
