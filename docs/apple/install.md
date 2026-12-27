# Install NØNOS on the MacBook Air M5

The route from a Mac running macOS to the first stage of NØNOS on the panel,
and back. Each step names the page that holds its commands, prompts and
what to do when it stops. Nothing here changes the macOS own volume group or
its Full Security boot policy; [macos-intact.md](macos-intact.md) is how
that is checked.

What runs today is the first stage: it reads the machine and reports it on
the panel ([a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md)). The
the support of kernel for each part of the M5 is in
[support.md](support.md).

## Which build

| Build | Adds to the Mac | Page |
|---|---|---|
| Development | the `NONOS` APFS volume, macOS installed onto it, the stage | [install-a1-dev.md](install-a1-dev.md) |
| Partition | the same, then the boot, store, plan and data areas as GPT partitions beside macOS ([`area.rs:21`](../../tools/nonos-install-mac/src/area.rs#L21 "AREAS")) | [install-partition.md](install-partition.md) |

The development build is the one for row A1. Its stage is signed with keys
made for that run, and the installer says so in red each time it runs
([`BANNER`](../../tools/nonos-install-mac/src/dev_trust.rs#L11 "BANNER")). A
release stage is signed by the release signer
([release-signing.md](release-signing.md)).

## Before starting

- A Time Machine backup that has completed (today or yesterday for the
  partition build). The installer reads `tmutil latestbackup` and stops
  without one ([`flow_prepare.rs:25`](../../tools/nonos-install-mac/src/flow_prepare.rs#L25 "latestbackup"), [`flow_partition.rs:38`](../../tools/nonos-install-mac/src/flow_partition.rs#L38 "latestbackup")); `prepare`
  goes on without one only when given `--go-on-without-backup`
  ([`main.rs:5`](../../tools/nonos-install-mac/src/main.rs#L5 "prepare")).
- The charger plugged in, and FileVault settled (`fdesetup status` says On
  or Off, not converting). The partition build checks both
  ([`preflight.rs:27`](../../tools/nonos-install-mac/src/preflight.rs#L27 "check"), [`flow_partition.rs:58`](../../tools/nonos-install-mac/src/flow_partition.rs#L58 "converting")).
- Free space in the macOS container: 60 GB for the development build
  ([`MIN_FREE`](../../tools/nonos-install-mac/src/guard.rs#L15 "MIN_FREE")), 203 GB for the partition build, which keeps 60 GB
  free after the four areas ([`flow_partition.rs:86`](../../tools/nonos-install-mac/src/flow_partition.rs#L86 "MIN_FREE")).
- A USB drive, and time for a full macOS reinstall onto the new volume.
- The three published hashes of the build being installed (`boot.bin`, its
  signature and the tarball), checked before the stage is placed.

## The steps

1. **Record the macOS boot policy.** Run the commands under "Before the
   install" in [macos-intact.md](macos-intact.md) and keep the output.
2. **Prepare.** The installer adds the `NONOS` volume (development build,
   step 3; partition build, step 2).
3. **Install macOS onto `NONOS`** from recoveryOS, which makes it a volume
   group of its own (development build, step 4).
4. **Verify and place the stage.** The installer checks the SHA-256 and
   both signatures before it writes anything (development build, step 5;
   [`flow_stage.rs:70`](../../tools/nonos-install-mac/src/flow_stage.rs#L70 "check")).
   With `--trackpad-firmware` it also reads the trackpad firmware of the macOS
   running and puts it behind the verified stage ([firmware.md](firmware.md)).
   If macOS does not give it, one line says why and the install goes on
   without a trackpad. This has not run on an M5.
5. **The recoveryOS step.** In the recoveryOS of the `NONOS` install, the
   recorded script lowers the policy of that install and configures the stage
   to boot (development build, step 6). The macOS policy is not named.
6. **Boot it.** Choose `NONOS` in the startup picker. The stage reports
   the machine on the panel; what the panel must show is in
   [a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md).
7. **Check macOS is intact.** Back in macOS, run the commands under "After
   the install" in [macos-intact.md](macos-intact.md); the output must read
   the same as step 1.
8. **Partition build only:** add the four areas
   ([install-partition.md](install-partition.md), step 3).

## Going back

Each install page ends with "Removing it": the installer removes exactly
what it recorded adding ([`flow_uninstall.rs:15`](../../tools/nonos-install-mac/src/flow_uninstall.rs#L15 "uninstall")), and the partition build grows the macOS container
back to its recorded size. The Time Machine backup is the fallback for
anything else.

## Rollback protection

The Mac has no TPM. The stage carries a compiled rollback floor and refuses
a kernel signed below it ([`admitted.rs:50`](../../nonos-apple-stage1/src/admitted.rs#L50 "floor")); [rollback.md](rollback.md) describes the floor
and the recorded floor of the boot area.
