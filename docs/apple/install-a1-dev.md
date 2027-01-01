# Installing the A1 stage on the M5, with the development of the installer build

This page is for the person installing the first stage of NØNOS on a MacBook
Air M5 for the A1 lab run ([a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md)).
It is the procedure, step by step, with every prompt the person sees and
what to do when a step stops. The stage is signed with keys made for this
run only. The installer development build says so in red each time it
runs ([`dev_trust.rs:11`](../../tools/nonos-install-mac/src/dev_trust.rs#L11 "BANNER")).

## What changes on the Mac

The installer adds one APFS volume, `NONOS`, to the container macOS runs
from; macOS is then installed onto it, which makes it a volume group of its
own. The boot policy of only that install is lowered, in its own recoveryOS.
The macOS volume group, its volumes and its Full Security policy are never
named by a command that changes anything: each step that changes a disk reads
the macOS group from the running system first and refuses it
([`nonos_group`](../../tools/nonos-install-mac/src/guard.rs#L101 "nonos_group"), [`plan_remove`](../../tools/nonos-install-mac/src/guard.rs#L130 "plan_remove"); tested in
[`m5_tests.rs:89`](../../tools/nonos-install-mac/src/tests/m5_tests.rs#L89 "a_record_naming_the_decoy_or_macos_group_removes_nothing") on the recorded `diskutil` output of the M5).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant H as Build host
    participant I as Installer (macOS)
    participant R as recoveryOS (1TR)
    participant N as NONOS install
    H->>I: boot.bin, boot.bin.sig, public keys, source (USB drive)
    I->>I: prepare: diskutil apfs addVolume, record the volume
    R->>N: Reinstall macOS onto NONOS (new volume group)
    I->>I: stage: check SHA-256 and both signatures
    I->>N: boot.bin, recovery.sh, record copy (NONOS - Data)
    R->>N: recovery.sh: bputil -nc, kmutil configure-boot
    N->>N: startup picker: NONOS enters boot.bin
```

## Before starting

- A Time Machine backup that has completed. `prepare` reads `tmutil
  latestbackup` and stops without one ([`flow_prepare.rs:25`](../../tools/nonos-install-mac/src/flow_prepare.rs#L25 "latestbackup"), [`guard.rs:84`](../../tools/nonos-install-mac/src/guard.rs#L84 "NoBackup")).
- At least 60 GB free in the macOS container ([`MIN_FREE`](../../tools/nonos-install-mac/src/guard.rs#L15 "MIN_FREE")).
- A USB drive, and time for a full macOS reinstall in step 4.

## Parts

- [Steps 1 to 3: the build host, macOS once, the NONOS volume](install-a1-dev-prepare.md)
- [Steps 4 to 7: macOS on NONOS, the stage, recoveryOS, the run](install-a1-dev-stage.md)

## When a step stops

The installer ends a stop with `stopped: <reason>` and the path of the log, and
changes nothing after the step named ([`main.rs:171`](../../tools/nonos-install-mac/src/main.rs#L171 "stopped")). The reasons are
[`Refusal`](../../tools/nonos-install-mac/src/guard.rs#L18 "Refusal") and [`Stop::Verify`](../../tools/nonos-install-mac/src/flow.rs#L21 "Verify"). The reasons a person can meet here:

| Reason | Meaning | What to do |
|---|---|---|
| `Refused(NoBackup)` | `tmutil latestbackup` names none | Let Time Machine finish a backup, or pass `--go-on-without-backup` to `prepare` |
| `Refused(TooLittleFree { .. })` | under 60 GB is free now ([`guard.rs:93`](../../tools/nonos-install-mac/src/guard.rs#L93 "MIN_FREE")) | Free space in macOS first |
| `Refused(AlreadyThere(..))` | a NONOS volume, or a record, is already there | Run `uninstall` first, or continue at step 4. If `uninstall` says `Refused(NoRecord)`, no record names that volume and the installer never removes it: if a `prepare` cut off partway left it, `sudo diskutil apfs deleteVolume <device>` does |
| `Refused(NoRecord)` | neither copy of the record is there, or both are empty ([`flow_uninstall.rs:17`](../../tools/nonos-install-mac/src/flow_uninstall.rs#L17 "NoRecord")) | Do step 3 first; at `uninstall`, there is nothing to remove |
| `Refused(NoGroupYet)` | macOS is not yet installed onto NONOS | Do step 4 |
| `Refused(RecordsDiffer)` | your copy of the record and root differ | See "Removing it" |
| `Verify(..)` | `boot.bin` fails its SHA-256 or a signature | Copy the files again from the build host |

In step 6, a stop after `bputil` says the policy of that NONOS is lowered,
prints it as `bputil -d` shows it, and prints the command that finishes the
step and `bputil -f -v <group>`, which restores NONOS to Full Security
([`recovery.rs:80`](../../tools/nonos-install-mac/src/recovery.rs#L80 "bputil")).

## Removing it

From the default macOS:

    sudo target/release/nonos-install-mac uninstall

It removes exactly the volume group it recorded, and nothing if there is no
record or the record names anything else ([`flow_uninstall.rs:15`](../../tools/nonos-install-mac/src/flow_uninstall.rs#L15 "uninstall")). A
recorded group that is already gone counts as removed, unless the volume
`prepare` added is still there: that goes only while it is named `NONOS`, with no
role and no group, and else `Refused(NotOurs(..))` names it and the record stays
([`guard.rs:140`](../../tools/nonos-install-mac/src/guard.rs#L140 "alone")). If it stops with
`RecordsDiffer` and your copy is the right one,
`sudo target/release/nonos-install-mac uninstall --adopt-user-record`
checks your copy against the disk (never the macOS group, only NONOS
volumes; [`adopt.rs:23`](../../tools/nonos-install-mac/src/adopt.rs#L23 "adopt")), keeps it as root copy too, and uninstalls.
If you have no copy, or an empty one, as after a `prepare` killed between its
two writes, the same command checks the root copy the same way, keeps it as
yours too, and uninstalls what it names ([`adopt.rs:28`](../../tools/nonos-install-mac/src/adopt.rs#L28 "alone")).

The startup picker then stops offering NONOS, since it lists volume groups.
The boot policy recoveryOS made in step 6 stays in the Apple iSC partition,
at `/System/Volumes/iSCPreboot/<the removed group UUID>`; it names a
group that no longer exists, so no boot reads it, and the installer never
writes that partition ([`boot_policy.rs:16`](../../tools/nonos-install-mac/src/boot_policy.rs#L16 "iSCPreboot")). `bputil -d` from macOS shows
the own policy of macOS unchanged. If Startup Disk was ever set to NONOS, set it
back to `Macintosh HD` (System Settings, General, Startup Disk). Both the
folder and the behaviour of the picker are yet to be confirmed on the M5.
