# Installing the A1 stage on the M5, with the development of the installer build

This is the procedure for the lab run of row A1
([a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md)): the first stage,
signed with throwaway development keys, installed on the MacBook Air M5 by
`nonos-install-mac`. macOS stays the default and is not changed. The keys
are made for this run only; nothing here uses the release keys, and the
development build says so in red every time it runs.

Every prompt the person sees is named below. The prompts of Apple are as
recoveryOS shows them on earlier Apple silicon Macs; note any that differ on
the M5 with a photograph.

## 1. On the build host

From the commit under test, in the repository:

    nix develop -c make nonos-mk-apple-stage1 \
        SIGNING_KEY=<scratch seed> KERNEL_MLDSA65_PUB=<scratch .pub> \
        KERNEL_MLDSA65_KEY=<scratch .seed> ARM_KERNEL_ATTEST_ROOT_BIN=<scratch 32 bytes> \
        APPLE_ROLLBACK_FLOOR=0

`APPLE_ROLLBACK_FLOOR` must be named; the build stops without it. 0, as
here, admits every signed kernel and is for this lab stage only.

Then the keys that sign the boot object, and its signature:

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
`nonos-bootloader/tools/sign-kernel`. Copy to a USB drive: `boot.bin`,
`boot.bin.sig`, `ed25519.pub`, `mldsa65.pub` and `nonos-src.tar.gz`, with
the SHA-256 printed. The two `.seed` files stay on the build host.

## 2. On the Mac, in macOS, once

1. The command line tools of Install Apple: `xcode-select --install`. A dialog
   asks to install the tools: Install, then Agree.
2. Install Rust for this user: `curl --proto '=https' -sSf https://sh.rustup.rs | sh`.
   It asks how to proceed: 1, the default. Then open a new terminal.
3. Unpack the source and build the development installer, with the drive
   mounted at `/Volumes/A1`:

        mkdir ~/nonos && tar xzf /Volumes/A1/nonos-src.tar.gz -C ~/nonos
        cd ~/nonos/tools/nonos-install-mac
        NONOS_TRUST_ANCHOR_PUBKEY=/Volumes/A1/ed25519.pub \
        NONOS_MLDSA65_PUBKEY=/Volumes/A1/mldsa65.pub \
            cargo build --release --features dev-trust

   The installer is `target/release/nonos-install-mac`. Its log is
   `~/Library/Logs/nonos-install-mac.log`; keep it with the run. It records
   what it makes twice: in `~/Library/Application Support/NONOS/` and in
   root copy, `/private/var/db/nonos-install/install-record.txt`, and acts only
   when the two are the same.

## 3. Add the NONOS volume

    sudo target/release/nonos-install-mac prepare

`sudo` asks for the password of this user. The installer prints the red
development banner, the volume group macOS runs from, whether Time Machine
has a completed backup, the APFS volumes before, adds the `NONOS` volume,
and prints the volumes after. It stops, changing nothing, with no backup
(unless `--go-on-without-backup` is given), with less than 60 GB free, or
if a NONOS volume is already there. Photograph the before and after lists.

## 4. Install macOS onto NONOS

Shut down. Hold the power button until "Loading startup options" appears,
choose Options, then Continue. recoveryOS asks to select a user you know
the password for, and the password of that user. Choose Reinstall macOS,
Continue, agree to the licence, and choose the disk `NONOS`, never
`Macintosh HD`. When it restarts into the new macOS, the setup assistant
asks for a country, an account (create a local administrator; note its
password, the next steps need it), and offers an Apple Account, FileVault
and the rest, all of which may be skipped. Then shut down and start the
default macOS again (hold the power button, choose `Macintosh HD`).

## 5. Verify and place the stage

    sudo target/release/nonos-install-mac stage --from /Volumes/A1 \
        --sha256 <the SHA-256 from step 1> --dev-trust /Volumes/A1

It checks `boot.bin` against that SHA-256 and both signatures before it
writes anything, finds the NONOS volume group (refusing those of macOS), records
it, and, if FileVault is on for NONOS, asks for the NONOS account
password to unlock its data volume. It writes `boot.bin`, `recovery.sh` and
`install-record.txt` to `NONOS - Data/nonos-install/`, and prints the
recoveryOS command and the SHA-256 of `recovery.sh`. Write that SHA-256
down: the next step checks the script against it.

## 6. The recoveryOS step

Shut down. Hold the power button until "Loading startup options" appears
and choose `NONOS`, then Options, then Continue: this is the recoveryOS of NONOS, entered as 1TR. It asks to select a user and that user
password: the NONOS account from step 4. If `NONOS - Data` is not mounted
(FileVault), mount it from Disk Utility (File, Mount; it asks for the same
password), then quit Disk Utility. Open Utilities, Terminal. First check
the script is the one the installer wrote:

    shasum -a 256 "/Volumes/NONOS - Data/nonos-install/recovery.sh"

(or `openssl dgst -sha256` on it, if `shasum` is not there). It must print
the SHA-256 written down in step 5; if it does not, stop. Then run:

    sh "/Volumes/NONOS - Data/nonos-install/recovery.sh"

It checks that this is NONOS paired one true recoveryOS, and that
`boot.bin` is still the verified one. Then `bputil` warns that it is
lowering the security of this one installation and asks for an
administrator user name and password; then `kmutil configure-boot` asks
for a password again. These change only the NONOS installation: macOS keeps
Full Security. It ends with "done". Photograph the terminal.

If it stops after `bputil` lowered the policy of NONOS, it says so, prints that
policy as `bputil -d` shows it, and prints the exact command that finishes
the step, and the one that restores NONOS to Full Security
(`bputil -f -v <group>`). Either way its log is kept beside `boot.bin` as
`recovery.log`; photograph the terminal and keep the log.

## 7. The run

Restart, hold the power button, choose `NONOS`. The A1 photograph and what
it must show are in [a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md).

## Removing it

From the default macOS: `sudo target/release/nonos-install-mac uninstall`.
It removes exactly the volume group it recorded, and nothing if there is no
record or the record names anything else. If it stops because root copy
of the record is missing or differs from yours, and yours is right,
`sudo target/release/nonos-install-mac uninstall --adopt-user-record`
checks your copy against the disk (never the group of macOS, only NONOS
volumes), keeps it as the copy of the root too, and uninstalls. The startup picker then stops
offering NONOS, since it lists volume groups. The boot policy recoveryOS
made for NONOS in step 6 stays in the iSC partition, at
`/System/Volumes/iSCPreboot/<the removed group UUID>`: it names a group
that no longer exists, so no boot reads it, and the installer does not
write the iSC partition of Apple. The installer prints that folder, and
`bputil -d` from macOS shows its own policy unchanged. If Startup Disk was
ever set to NONOS, set it back to `Macintosh HD` (System Settings, General,
Startup Disk).
