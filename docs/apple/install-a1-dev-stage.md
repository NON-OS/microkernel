# Installing the A1 stage: steps 4 to 7

This page covers installing macOS onto the NONOS volume, placing the stage,
the recoveryOS step and the first run.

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
writes anything ([`verify.rs:80`](../../tools/nonos-install-mac/src/verify.rs#L80 "check"), [`flow_stage.rs:70`](../../tools/nonos-install-mac/src/flow_stage.rs#L70 "check")). It finds the NONOS volume group,
refusing the macOS, and records it. If FileVault is on for NONOS, it asks for
the password of the NONOS account to unlock the data volume
([`flow_stage.rs:117`](../../tools/nonos-install-mac/src/flow_stage.rs#L117 "unlockVolume")). It writes
`boot.bin`, `recovery.sh` and a copy of the record to `NONOS -
Data/nonos-install/`, onto that volume only ([`write_on`](../../tools/nonos-install-mac/src/files.rs#L45 "write_on") checks the device
of the folder). It prints the recoveryOS command and the
SHA-256 of `recovery.sh`: write that SHA-256 down.

## 6. The recoveryOS step

Options in the startup options starts the recoveryOS paired with the
current startup disk, not with the volume selected in the list. On the M5,
with `Macintosh HD` as startup disk, Options gave the 26.6 recoveryOS of
macOS, and the script stopped at its first check, which
asks to choose NONOS at startup, with nothing changed. So first, in the default macOS: System
Settings, General, Startup Disk, choose `NONOS` and authenticate, without
restarting from there.

Shut down. Hold the power button until "Loading startup options" appears,
choose Options, then Continue. It asks for a user and the password of that
user: the NONOS account from step 4. Open Utilities, Terminal. `sw_vers` must
print the macOS version installed on NONOS in step 4; if it prints the
version of `Macintosh HD`, this is the wrong recoveryOS: stop. If `ls
/Volumes` has no `NONOS - Data` (FileVault), open it with the same password:

    diskutil apfs unlockVolume <the NONOS group UUID that stage printed>

Then check the script. The 26.x recoveryOS on the M5 has neither `shasum`
nor `openssl`; it has `sha256sum` ([`recovery.rs:115`](../../tools/nonos-install-mac/src/recovery.rs#L115 "sha256sum")):

    sha256sum "/Volumes/NONOS - Data/nonos-install/recovery.sh"

It must print the SHA-256 from step 5; if it does not, stop here. Then run:

    sh "/Volumes/NONOS - Data/nonos-install/recovery.sh"

The script checks that this is NONOS paired one true recoveryOS, that
each volume it names is in the group of NONOS, and that the object it
registers is still the verified one ([`recovery.rs:89`](../../tools/nonos-install-mac/src/recovery.rs#L89 "Paired"), [`recovery.rs:127`](../../tools/nonos-install-mac/src/recovery.rs#L127 "digest")). `bputil` then warns that it is lowering
the security of this one installation and asks for an administrator
user name and password; `kmutil configure-boot` asks for a password again.
It ends with "done" ([`recovery.rs:138`](../../tools/nonos-install-mac/src/recovery.rs#L138 "done")). However it ends once
the data volume is mounted, its log is kept beside that object as `recovery.log`
([`recovery.rs:82`](../../tools/nonos-install-mac/src/recovery.rs#L82 "LOG")); a stop before that leaves it only in
`/tmp/nonos-recovery.log` of that recoveryOS.

On an M4-class or later Mac, where iBoot refuses a raw boot object with
"the version of macOS on the selected disk needs to be reinstalled",
`stage` also writes `stage1.macho`, the verified `boot.bin` wrapped as the
Mach-O those SoCs enter ([`macho.rs:4`](../../tools/nonos-install-mac/src/macho.rs#L4 "selected")), and the script registers it
with `kmutil configure-boot --compress` ([`recovery.rs:145`](../../tools/nonos-install-mac/src/recovery.rs#L145 "macho")), which takes
minutes. If `sysctl` does not name the chip, `stage` stops with
`Unreadable("the chip of this Mac")` before it writes anything
([`flow_stage.rs:78`](../../tools/nonos-install-mac/src/flow_stage.rs#L78 "generation")). On the M5 the stage ran this way on 10 Dec 2026.

## 7. The run

Restart: `NONOS` is the startup disk, so the stage is entered directly. What
the panel must show is in [a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md).
Then hold the power button until the startup options appear, choose
`Macintosh HD`, and set it back as the startup disk (System Settings,
General, Startup Disk).
