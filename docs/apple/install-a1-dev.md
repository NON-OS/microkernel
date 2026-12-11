# Installing the A1 stage on the M5, with the development of the installer build

This page is for the person installing the first stage of NØNOS on a MacBook
Air M5 for the A1 lab run ([a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md)).
It is the procedure, step by step, with every prompt the person sees and
what to do when a step stops. The stage is signed with keys made for this
run only. The installer development build says so in red each time it
runs (`tools/nonos-install-mac/src/dev_trust.rs`, `BANNER`).

## What changes on the Mac

The installer adds one APFS volume, `NONOS`, to the container macOS runs
from; macOS is then installed onto it, which makes it a volume group of its
own. The boot policy of Only that install is lowered, in its own recoveryOS.
The macOS volume group, its volumes and its Full Security policy are never
named by any command the installer runs: every step reads the macOS group
from the running system first and refuses it
(`tools/nonos-install-mac/src/guard.rs`, `nonos_group`, `plan_remove`;
tested in `tools/nonos-install-mac/src/tests/m5_tests.rs` on the recorded `diskutil` output of the M5).

```mermaid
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
  latestbackup` and stops without one (`tools/nonos-install-mac/src/flow_prepare.rs`).
- At least 60 GB free in the macOS container (`MIN_FREE` in `tools/nonos-install-mac/src/guard.rs`).
- A USB drive, and time for a full macOS reinstall in step 4.

## 1. On the build host

From the commit under test, in the repository:

    nix develop -c make nonos-mk-apple-stage1 \
        SIGNING_KEY=<scratch seed> KERNEL_MLDSA65_PUB=<scratch .pub> \
        KERNEL_MLDSA65_KEY=<scratch .seed> ARM_KERNEL_ATTEST_ROOT_BIN=<scratch 32 bytes> \
        APPLE_ROLLBACK_FLOOR=0

`APPLE_ROLLBACK_FLOOR` must be named, and the build stops without it
(`nonos-apple-stage1/build.rs`). 0 admits every signed kernel and is for
this lab stage only ([rollback.md](rollback.md)). Then the keys that sign
the boot object, and its signature:

    mkdir a1 && head -c 32 /dev/urandom > a1/ed25519.seed
    capsule-sign keygen --alg mldsa65 --out a1/mldsa65
    sign-kernel --boot-object --key a1/ed25519.seed \
        --mldsa65-key a1/mldsa65.seed --mldsa65-pub a1/mldsa65.pub \
        -i target/apple-stage1/boot.bin -o a1/boot.bin.sig \
      | sed -n 's/^Public Key (hex): //p' \
      | python3 -c 'import sys; sys.stdout.buffer.write(bytes.fromhex(sys.stdin.read().strip()))' \
      > a1/ed25519.pub
    cp target/apple-stage1/boot.bin a1/
    shasum -a 256 a1/boot.bin
    git archive --format=tar.gz -o a1/nonos-src.tar.gz HEAD

`capsule-sign` is `nonos-sign` binary and `sign-kernel` is
`nonos-bootloader/tools/sign-kernel`. Copy `boot.bin`, `boot.bin.sig`,
`ed25519.pub`, `mldsa65.pub` and `nonos-src.tar.gz` to the Mac, on a USB
drive or by any other means, and write down the SHA-256. The two `.seed` files stay on the build host.

## 2. On the Mac, in macOS, once

1. Install the Apple command line tools: `xcode-select --install`. A dialog
   asks to install the tools: Install, then Agree.
2. Install Rust for this user: `curl --proto '=https' -sSf https://sh.rustup.rs | sh`.
   It asks how to proceed: 1, the default. Then open a new terminal.
3. The five files may sit in any folder: a USB drive mounted at
   `/Volumes/A1`, or a copy such as `~/Desktop/A1`. Name it once, then
   unpack the source and build the development installer:

        A1=~/Desktop/A1
        mkdir ~/nonos-a1 && tar xzf "$A1/nonos-src.tar.gz" -C ~/nonos-a1
        cd ~/nonos-a1/tools/nonos-install-mac
        NONOS_TRUST_ANCHOR_PUBKEY="$A1/ed25519.pub" \
        NONOS_MLDSA65_PUBKEY="$A1/mldsa65.pub" \
        SDKROOT=$(xcrun --sdk macosx26.5 --show-sdk-path) \
            cargo build --release --features dev-trust

   `SDKROOT` must name the macOS 26.5 SDK. With the macOS 27 beta SDK
   selected, the link fails with `unknown architecture arm64e.x1`. Use
   `~/nonos-a1`, never `~/nonos`, which may already hold another build
   source (those of the partition installer).

The installer is `~/nonos-a1/tools/nonos-install-mac/target/release/nonos-install-mac`;
the steps below run it from that folder. Its log is
`~/Library/Logs/nonos-install-mac.log`; keep it with the run. It records
what it makes twice, in `~/Library/Application Support/NONOS/` and in
root copy, `/private/var/db/nonos-install/install-record.txt`, and acts
only when the two are the same record (`tools/nonos-install-mac/src/records.rs`).

## 3. Add the NONOS volume

First confirm the backup finished: System Settings, General, Time Machine
shows the time of the latest backup, and `tmutil latestbackup` prints its path.
`prepare` stops without one.

What this step changes on disk: it adds one empty APFS volume, `NONOS`,
to the container macOS runs from, and writes the install record (in
`~/Library/Application Support/NONOS/` and
`/private/var/db/nonos-install/`). Nothing else: no existing volume is
resized, renamed or written. To undo it before step 4, run
`sudo target/release/nonos-install-mac uninstall`, which removes exactly
that volume and the record.

    cd ~/nonos-a1/tools/nonos-install-mac
    sudo target/release/nonos-install-mac prepare

`sudo` asks for the password of this user. The installer prints the red banner,
the volume group macOS runs from, whether Time Machine has a completed
backup, and the APFS volumes before; it adds `NONOS` and prints the volumes
after. Photograph both lists.

## 4. Install macOS onto NONOS

Shut down. Hold the power button until "Loading startup options" appears,
choose Options, then Continue. recoveryOS asks to select a user you know
the password for, and the password of that user. Choose Reinstall macOS,
Continue, agree to the licence, and choose the disk `NONOS`, never
`Macintosh HD`. When it restarts into the new macOS, the setup assistant
asks for a country and an account: create a local administrator and note
its password, which steps 5 and 6 need. The Apple Account, FileVault and
the rest may be skipped. Then shut down and start the default macOS again
(hold the power button, choose `Macintosh HD`).

## 5. Verify and place the stage

    sudo target/release/nonos-install-mac stage --from "$A1" \
        --sha256 <the SHA-256 from step 1> --dev-trust "$A1"

`--from` and `--dev-trust` take the folder from step 2 as a path; the shell
expands `$A1` before `sudo` runs. In a new terminal, set `A1` again first.

It checks `boot.bin` against that SHA-256 and both signatures before it
writes anything (`tools/nonos-install-mac/src/verify.rs`). It finds the NONOS volume group,
refusing the macOS, and records it. If FileVault is on for NONOS, it asks for
the password of the NONOS account to unlock the data volume. It writes
`boot.bin`, `recovery.sh` and a copy of the record to `NONOS -
Data/nonos-install/`, onto that volume only (`write_on` in `tools/nonos-install-mac/src/files.rs`
checks the device of the folder). It prints the recoveryOS command and the
SHA-256 of `recovery.sh`: write that SHA-256 down.

## 6. The recoveryOS step

Options in the startup options starts the recoveryOS paired with the
current startup disk, not with the volume selected in the list. On the M5,
with `Macintosh HD` as startup disk, Options gave the 26.6 recoveryOS of
macOS, and the script stopped at its first check, "not NONOS paired
recoveryOS", with nothing changed. So first, in the default macOS: System
Settings, General, Startup Disk, choose `NONOS` and authenticate, without
restarting from there.

Shut down. Hold the power button until "Loading startup options" appears,
choose Options, then Continue. It asks for a user and the password of that
user: the NONOS account from step 4. Open Utilities, Terminal. `sw_vers` must
print the macOS version installed on NONOS in step 4; if it prints the
version of `Macintosh HD`, this is the wrong recoveryOS: stop. If `ls
/Volumes` has no `NONOS - Data` (FileVault), unlock it with the same password:

    diskutil apfs unlockVolume <the NONOS group UUID that stage printed>

Then check the script. The 26.x recoveryOS on the M5 has neither `shasum`
nor `openssl`; it has `sha256sum`:

    sha256sum "/Volumes/NONOS - Data/nonos-install/recovery.sh"

It must print the SHA-256 from step 5; if it does not, stop here. Then run:

    sh "/Volumes/NONOS - Data/nonos-install/recovery.sh"

The script checks that this is NONOS paired one true recoveryOS, that
each volume it names is in the group of NONOS, and that `boot.bin` is still the
verified one (`tools/nonos-install-mac/src/recovery.rs`). `bputil` then warns that it is lowering
the security of this one installation and asks for an administrator
user name and password; `kmutil configure-boot` asks for a password again.
It ends with "done". Photograph the terminal. Its log is kept beside
`boot.bin` as `recovery.log` however it ends.

On an M4-class or later Mac, where iBoot refuses a raw boot object with
"the version of macOS on the selected disk needs to be reinstalled",
`stage` also writes `stage1.macho`, the verified `boot.bin` wrapped as the
Mach-O those SoCs enter (`tools/nonos-install-mac/src/macho.rs`), and the
script registers it with `kmutil configure-boot --compress`, which takes
minutes. On the M5 the stage ran this way on 10 Dec 2026.

## 7. The run

Restart: `NONOS` is the startup disk, so the stage is entered directly. What
the photograph must show is in [a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md).
Then hold the power button until the startup options appear, choose
`Macintosh HD`, and set it back as the startup disk (System Settings,
General, Startup Disk).

## When a step stops

The installer ends a stop with `stopped: <reason>` and the path of the log, and
changes nothing after the step named. The reasons a person can meet here:

| Reason | Meaning | What to do |
|---|---|---|
| `Refused(NoBackup)` | `tmutil latestbackup` names none | Let Time Machine finish a backup, or pass `--go-on-without-backup` to `prepare` |
| `Refused(TooLittleFree { .. })` | under 60 GB would be left free | Free space in macOS first |
| `Refused(AlreadyThere(..))` | a NONOS volume, or a record, is already there | Run `uninstall` first, or continue at step 4 |
| `Refused(NoGroupYet)` | macOS is not yet installed onto NONOS | Do step 4 |
| `Refused(RecordsDiffer)` | your copy of the record and root differ | See "Removing it" |
| `Verify(..)` | `boot.bin` fails its SHA-256 or a signature | Copy the files again from the build host |

In step 6, a stop after `bputil` says the policy of that NONOS is lowered,
prints it as `bputil -d` shows it, and prints the command that finishes the
step and `bputil -f -v <group>`, which restores NONOS to Full Security.

## Removing it

From the default macOS:

    sudo target/release/nonos-install-mac uninstall

It removes exactly the volume group it recorded, and nothing if there is no
record or the record names anything else (`tools/nonos-install-mac/src/flow_uninstall.rs`). A
recorded group that is already gone counts as removed. If it stops with
`RecordsDiffer` and your copy is the right one,
`sudo target/release/nonos-install-mac uninstall --adopt-user-record`
checks your copy against the disk (never the macOS group, only NONOS
volumes; `tools/nonos-install-mac/src/adopt.rs`), keeps it as root copy too, and uninstalls.

The startup picker then stops offering NONOS, since it lists volume groups.
The boot policy recoveryOS made in step 6 stays in the Apple iSC partition,
at `/System/Volumes/iSCPreboot/<the removed group UUID>`; it names a
group that no longer exists, so no boot reads it, and the installer never
writes that partition (`tools/nonos-install-mac/src/boot_policy.rs`). `bputil -d` from macOS shows
The macOS own policy unchanged. If Startup Disk was ever set to NONOS, set it
back to `Macintosh HD` (System Settings, General, Startup Disk). Both the
folder and the behaviour of the picker are yet to be confirmed on the M5 with a
photograph.
