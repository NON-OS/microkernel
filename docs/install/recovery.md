# Recovery

What the Recovery boot mode gives you, how to read what a disk holds, and how to start over when nothing else works.

## Start Recovery

Choose Recovery in the boot menu: press `5`, then Enter ([Boot modes](boot-modes.md)). An installed disk starts without the menu: press any key while the Ø fills, and the menu opens once the checks are done. The entry is on the stick and on an installed disk alike, because the installer writes the same loader that booted the stick.

Boot Recovery from the disk whose files you want, with no NONOS stick plugged in. The kernel keeps the disk the loader was read from, and never another NONOS disk in its place, so Recovery from the stick opens the store of the stick and a volume in memory, not that of the installed system.

The loader checks the kernel exactly as for a Standard boot, so a disk whose kernel the loader refuses does not start Recovery either. Recovery changes only what the kernel starts.

## What runs

- No network driver and no network service start, and no program holds the Network [capability](../overview/glossary-boot-root-record.md#capability), so nothing can reach a network.
- First-boot setup is skipped, and a Terminal opens once the desktop is up.
- Of the optional apps, only Files and the Editor are available, beside the Terminal and Settings every boot has.
- The splash of the Terminal reads `NONOS, Recovery boot: no network`.
- The [store](../overview/glossary-linux-personality.md#store) and the [data volume](../overview/glossary-claim-epoch.md#data-volume) open as on any other boot of the same disk: the boot mode decides which programs start, not which storage is read.

## What you can do in Recovery

Read the kernel log in the Terminal. `log` shows the newest 200 lines, `log` with words shows only the lines that name one of them, and `log >` keeps the lines in a file:

```
log
log tpm data
log > boot-log.txt
```

Not tested in this release.

The log is there on `standard`, `qemu` and development images: the kernel keeps the first and the last 64 KiB of what it writes to its console in memory, for `log` to read. On a `standard` image those are the lines of the kernel itself only, since no capsule writes to the console there; a `qemu` or development image has the capsules' lines too. A `hardened` or `airgapped` image keeps nothing, and `log` prints `log: no line matches`.

Look through your files in Files and the Editor. On an installed system a file reaches the disk in one of two ways: a program keeps it in the store, for example with `keep` and the path of the file in the Terminal, or it is imported into the data volume, as Qwen models are. Files does not show the data volume: its `/data` folder belongs to the file store. Files that were never kept lived in memory and are gone.

## What Recovery cannot do

- It cannot copy files to a USB stick or another disk. The file service keeps files in memory and in the NONOS store, and mounts no other file system, and the USB storage driver serves sectors, not files.
- It cannot reach a network, by design.
- It cannot open a data volume the TPM no longer gives the key for.

## When the data volume does not open

The installed data volume opens only on the machine that made it, in the same boot state: its key is derived by the [TPM](../overview/glossary-stark-proof.md#tpm) under [PCRs](../overview/glossary-linux-personality.md#pcr) 0, 4, 7 and 9, and never stored. After a firmware update or a change to Secure Boot, the TPM gives another key, and the kernel leaves the volume closed rather than format over it. A program that asks for the volume then gets EIO, and the serial console says `[DATA] refused with EIO: Unopenable`, or `MachineKey(...)` in place of `Unopenable` when the TPM gave no key at all.

To get it back, put the firmware and the Secure Boot setting back as they were when the volume was made, and boot again. A reinstall erases the volume for good.

## Start over

If the installed system does not boot, or you want a clean one:

1. Plug the stick in and boot it. Open the firmware boot menu and choose the stick.
2. Choose `Install NØNOS` and answer setup. If the stick kept its answers under an earlier release, setup does not run and the installer opens at once.
3. Choose the old disk, type its word, and let the installer write and read it back ([Install to disk](install-to-disk.md)).

This erases the old store and data volume. To give the disk to another system instead, remove NØNOS from it ([Remove NØNOS from a disk](install-to-disk.md#remove-nonos)). If the stick itself is refused, the screen says why: see [Troubleshooting](troubleshooting.md).

## Where this comes from

- Start Recovery
  - The disk the loader was read from is kept, and no other NONOS disk in its place when the loader came through USB or read the store from that disk: `selected` in [`src/hardware/block_device/select.rs:33-45`](../../src/hardware/block_device/select.rs#L33-L45 "selected"), and `settle` in [`src/hardware/block_device/settle.rs:33-50`](../../src/hardware/block_device/settle.rs#L33-L50 "settle").
  - The loader ran the profile checks, and the kernel changes what it starts: `BootProfile` in [`src/boot/handoff/api/profile.rs:25-33`](../../src/boot/handoff/api/profile.rs#L25-L33 "BootProfile").
- What runs
  - No network driver or service starts: `refused` in [`src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs:35-40`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L35-L40 "refused").
  - No program keeps the Network capability: `caps` in `src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:48-55`.
  - Setup skipped, then a Terminal: `skips_setup` in [`src/userspace/init/spawn_plan/wizard_plan.rs:30-48`](../../src/userspace/init/spawn_plan/wizard_plan.rs#L30-L48 "skips_setup").
  - Only Files and the Editor: `withheld` in [`src/userspace/init/app_choice/profile.rs:36-43`](../../src/userspace/init/app_choice/profile.rs#L36-L43 "withheld").
  - The splash line: `os_line` in [`userland/capsule_terminal/src/paint/fetch_boot.rs:17-26`](../../userland/capsule_terminal/src/paint/fetch_boot.rs#L17-L26 "os_line").
  - Storage opened the same on every boot mode: `open_machine_volume` in [`src/fs/blockfs_volume/open_machine.rs:36-73`](../../src/fs/blockfs_volume/open_machine.rs#L36-L73 "open_machine_volume").
- What you can do in Recovery
  - The newest 200 lines, words and `>`: `NEWEST` in [`userland/capsule_terminal/src/command/builtin/log_lines.rs:27-41`](../../userland/capsule_terminal/src/command/builtin/log_lines.rs#L27-L41 "NEWEST").
  - The log kept with `nonos-log-tail` or capsule serial output: `keep` in [`src/sys/serial/tail.rs:51-52`](../../src/sys/serial/tail.rs#L51-L52 "keep"). `standard` drops only `capsule-serial-debug`, and `hardened` and `airgapped` drop `nonos-log-tail` as well: `tailFeatures` and each profile `drop` in [`tools/nix/config.nix:96-133`](../../tools/nix/config.nix#L96-L133 "tailFeatures"). `log: no line matches` from `run` in [`userland/capsule_terminal/src/command/builtin/log_lines.rs:27-44`](../../userland/capsule_terminal/src/command/builtin/log_lines.rs#L27-L44 "NEWEST").
  - Keeping a file in the store: `persist` in [`userland/capsule_terminal/src/command/builtin/nox/keep.rs:17-30`](../../userland/capsule_terminal/src/command/builtin/nox/keep.rs#L17-L30 "persist").
- What Recovery cannot do
  - Files in memory and in the store only: `capsule_vfs` in [`userland/capsule_vfs/README.md:5-9`](../../userland/capsule_vfs/README.md#L5-L9 "capsule_vfs").
  - The USB storage driver serves sectors: `capsule_driver_usb_msc` in [`userland/capsule_driver_usb_msc/README.md:5-8`](../../userland/capsule_driver_usb_msc/README.md#L5-L8 "capsule_driver_usb_msc").
- When the data volume does not open
  - PCRs 0, 4, 7 and 9: `BOUND_PCRS` in [`src/security/tpm/machine_key/pcrs.rs:24-27`](../../src/security/tpm/machine_key/pcrs.rs#L24-L27 "BOUND_PCRS").
  - Left closed, never formatted over: `mount_or_format` in [`src/fs/blockfs_volume/mount_or_format.rs:54-80`](../../src/fs/blockfs_volume/mount_or_format.rs#L54-L80 "mount_or_format").
  - EIO, with `Unopenable` or `MachineKey(...)`: `errno` in [`src/syscall/microkernel/data/errno.rs:30-53`](../../src/syscall/microkernel/data/errno.rs#L30-L53 "errno").

## See also

- [Boot modes](boot-modes.md)
- [Update](update.md)
- [Troubleshooting](troubleshooting.md)
- [Terminal](../using/terminal.md)
- [Files](../using/files.md)
