# Install to disk

Put NONOS on a disk in this computer: how the installer picks the disk, what it writes there, what it refuses, and how you know the install worked.

## Start the installer

The installer is `capsule_install`. It writes the system this machine is running onto a disk you name, with its package [store](../overview/glossary-linux-personality.md#store) and an encrypted [data volume](../overview/glossary-claim-epoch.md#data-volume). There are three ways in:

- Boot the stick and choose `Install NØNOS` in the boot menu. Setup opens with Install chosen on its Mode step. When you finish the Review step, the installer takes the whole screen, with no desktop behind it. If the stick kept its answers under an earlier release, setup does not run and the installer opens at once.
- Choose `Install to this computer` on the Mode step of setup, on any boot that runs setup.
- From the desktop, type `open install` in a Terminal ([`userland/capsule_terminal/src/command/builtin/nox/run.rs:33`](../../userland/capsule_terminal/src/command/builtin/nox/run.rs#L33 "launch_named"); `install` alone is the package command), or in a live session choose `Install NØNOS` in the offer the desktop shows ([`userland/capsule_desktop_shell/src/server/handlers/live_prompt/click.rs:20-21`](../../userland/capsule_desktop_shell/src/server/handlers/live_prompt/click.rs#L20-L21 "INSTALLER")). The installer then runs in a window. No image has the Install tile of the dock ([`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")).

If you leave the full-screen installer without installing, the desktop starts, and the kernel log says `[INIT] installer ended without a restart; starting the desktop`. A kernel built without the installer stops an install boot with `Install NONOS: this image has no installer`, before anything starts.

## The screens

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
stateDiagram-v2
  Welcome --> Proofs
  Proofs --> Disks
  Disks --> Confirm
  Confirm --> Writing
  Writing --> Verifying
  Verifying --> Owner
  Owner --> Done
  Verifying --> Done
  Writing --> Failed
  Verifying --> Failed
  Failed --> Disks
```

The screens run in a fixed order. Nothing touches the disk before you press Enter on Confirm.

1. Welcome, titled `Install NØNOS`. Read what will be written: the loader and kernel sizes, the kernel measurement, the boot verdict, the firmware [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) state and the [TPM](../overview/glossary-stark-proof.md#tpm). Press Enter. On a boot from an installed NØNOS, a line under them offers `Prepare this computer for an update`, which P runs, and gives its answer; it is there too when this boot has nothing to install ([Update](update.md#update-and-keep-your-data)).
2. Proofs, titled `What this boot proved`. Read what each proof found. `VERIFIED` and `FAILED` are verdicts a check reached. `SELF-REPORTED` is a pass on the loader word alone, with nothing measuring it. `NOT VERIFIED`, `NOT CHECKED` and `UNKNOWN` are not passes. Press Enter to list the disks.
3. Disks, titled `Choose the disk`. Choose a disk with Up and Down, press `r` to look again, and press Enter.
4. Confirm, titled `Erase this disk`. The first block names the disk by model, size, bus and serial, or by where it is attached when it gives no serial, and says what is on it and what becomes of that. It is solid amber when something on the disk will be lost, which is every erase, even of a disk whose first sectors are empty. Read it and what is written, type the disk word, and press Enter. On a NØNOS disk whose data an update can keep, Confirm offers `Update NØNOS (keep my data)` and `Erase everything and install` instead, and on the update row it is titled `Update this disk` ([Update](update.md#update-and-keep-your-data)). When X on the Disks screen asked to remove NØNOS, it is titled `Remove NØNOS`.
5. Writing, titled `Writing`. Watch the bar. When toolchains go down with the system, they are copied from the stick before the table, and the screen says so and gives their own rate. Escape stops the write only until the new partition table starts, and leaves a disk with no partition table. An update writes no table: over a disk installed with toolchains it settles those first, and Escape stops it until its last write and leaves the data as it was. The key line says `Do not power off` for as long as the disk is written or read back, and names Escape only while it stops the write.
6. Verifying, titled `Reading back`. Every sector written is read back and compared. This cannot be stopped.
7. TPM ownership, after an install on a machine whose TPM holds the rollback record of NØNOS and has no owner yet. It asks `Shall NØNOS take ownership of this computer's TPM?`: Y takes it, N leaves the TPM as it is. The owner keeps the record that stops an older NØNOS from starting here. With NØNOS as owner, another operating system needs a TPM clear in the firmware settings before it can use the TPM, and the clear does not lower the rollback protection of NØNOS, because the disk keeps the record too ([The owner of the TPM](../security/rollback-floor-authorisation-owner.md)).
8. Done, titled `Installed`, or `Updated` after an update. Remove the USB stick, then press Enter to restart.

The Failed screen, titled `Stopped`, says what happened, which disk it happened to and what state that disk is in, and what to do. The state is in amber when a write was sent to the disk, and not when nothing was. An update that stopped at the toolchains says that the disk starts as it did before, perhaps without them. When another disk stands where the one you chose was, the screen gives the name and serial as those of the disk chosen. Enter there looks at the disks again and goes back to them.

Escape steps back. On Welcome and on Stopped it closes the installer, and on Done it closes a windowed installer, or a full-screen one once a restart was asked and refused, so the person reaches the desktop and can power off there. Full screen, the Power key asks to power off and wipe memory, Enter answers it and Escape takes the question down; while the disk is written or read back it asks nothing and the warning says power off waits until the disk is written. While the disk is written, Escape only stops the write early; during the read-back no key does anything.

## Which disks are offered

The Disks screen lists every disk the NVMe, SATA, virtio-blk, eMMC (Intel SDHCI), UFS, IDE, virtual SCSI and Realtek SD card reader drivers serve. The installer has listed an eMMC and a UFS disk under QEMU; no install onto either is recorded in this release ([storage coverage](../hardware/coverage-storage.md)). Each row gives the model or the bus, the size, the serial or, without one, where the disk is attached (`nvme0`, `nvme1`), the block size when it is not 512 bytes, and what the disk holds now: `first sectors empty`, `NØNOS installed`, `another system (GPT)`, `another system (MBR)`, `holds data, but no partition table NØNOS knows` or `did not answer a read`. Empty first sectors are not an empty disk: Btrfs, mdadm and bcache on a whole disk write further in, so the Confirm screen warns of such a disk as of any other.

Some rows are not targets, and say why:

- The stick this boot came from is left off the list, by the loader record of its partition.
- A disk that holds a copy of the running loader, with no such record to tell it from the stick, reads `holds the loader this boot ran, so it may be the boot disk: not offered`.
- A controller that gave no disk reads, for example, `SATA controller found, no disk on it (empty, or its driver did not start)`. Many laptops have a SATA controller with nothing on it beside an NVMe disk; that line is then expected and harmless.
- A disk whose first sectors do not read reads `its first sectors did not read:` with the driver status, and `not offered`.

USB disks never appear: the list asks the drivers named above, and the USB storage driver is not one of them. While the list has nothing to install to, or a driver is missing, it looks again every two seconds, or after four times as long as the last look took when that is longer. Press `r` to look at once. With no disk and an Intel RST or VMD controller on the bus, the screen says `Intel RST/VMD is on: set the BIOS storage mode to AHCI (or turn VMD off), then start from this stick again.` It adds that a Windows already on the computer may need switching to AHCI first, or it will not start after the change.

## The confirmation word

The Confirm screen shows the word to type above the field, with what it does: `Type "817k" to erase this disk and install NØNOS.` The word is the last four characters of the disk serial, in lower case, when they are printable. Otherwise it is the bus name, `nvme`, `sata`, `virtio`, `emmc`, `ufs`, `sd`, `ide` or `scsi`, with the instance number after it past the first, as in `sata1`. Once the word is right the line reads `Enter will erase this disk and install NØNOS.`, in amber when data on the disk will be lost, and only then does the key line at the foot of the screen name Enter.

What you type is turned to lower case. Enter does nothing until the word matches and the plan for the disk is made, so no single key can start an erase.

## What is refused before anything is written

The installer makes the whole plan when you choose the disk, and says on the Confirm screen why a disk cannot take NONOS:

| Message | Why |
|---|---|
| `the disk holds ...; NØNOS needs a disk of at least ... (2177 MiB)` | the disk is smaller than 2177 MiB, the floor for every image whose boot files fit in 1 GiB |
| `This disk uses 4096-byte blocks, and NØNOS lays its partition table out in 512-byte ones, which firmware would not find here` | the disk logical blocks are not 512 bytes |
| `this boot's store is still loading; choose the disk again` | the running store is not loaded yet, so what it carries is not all there |
| `the kernel gave no entropy for the identifiers` and an errno | no randomness for the disk and partition GUIDs |
| `that disk has no working driver` | the row is not a disk the installer can write |

The partitions the installer lays out, what it carries and what it leaves on the disk, and what an update writes instead, are in [What is written](install-to-disk-written.md).

## How long it takes

The write and the read-back move 2 MiB per step. The screen shows the percentage, the bytes and the rate the disk acknowledged, and the Done screen gives the write time in seconds. This release records no typical duration.

## After the install

The Done screen says `Remove the USB stick, then press Enter to restart.`

1. Remove the USB stick.
2. Press Enter. The machine restarts.
3. If the machine does not start NONOS from the disk, choose that disk in the firmware boot menu.

The installer writes no firmware boot entry: the firmware finds the loader at the fallback path `EFI/BOOT/BOOTX64.EFI`. The installed disk shows the same boot menu as the stick, because it carries the same loader. The stick has to come out because the firmware may start it again instead of the disk. The kernel keeps the disk the loader was read from, and never another NONOS disk in its place: a boot from the stick is a stick session, amnesic and with setup, however the internal disk is set up. When the kernel cannot drive the stick, it reads the copy the loader made of the store of the stick, keeps nothing, and says `[BLOCK] the disk this boot came from is not driven` once on the serial console. The platform panel of the boot menu says which disk started: `STARTING FROM` is `USB STICK`, `INTERNAL DISK` for an NVMe or SATA disk, or `THIS DISK` for any other.

On its first boot, the first time a program asks for the data volume, the kernel finds the cleared key header, derives the volume key from the TPM and formats the volume, and the log says `[DATA] formatted a volume of` with its size in sectors. Without a TPM the volume stays closed: the program gets EIO, and the serial console says `[DATA] refused with EIO: MachineKey(...)`. The `[DATA] no machine key` line of the kernel itself goes to its structured log, which nothing installs in this release, so it does not print. Setup does not run there when the answers of setup came with the store.

Installing to an internal NVMe disk and booting from it was reported on real hardware. Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

<a id="remove-nonos"></a>

## Remove NØNOS from a disk

To give a disk back to another system, start the installer from the stick, highlight the NØNOS disk on the Disks screen and press X, `Remove NØNOS`. Confirm is then titled `Remove NØNOS`: type the disk word and press Enter. The removal clears the first sectors of the boot partition, the header of the store, the plan and the key header, the header ring of the data volume, the list of the toolchains, and both partition tables, and the Done screen is titled `Removed`. The disk is left with no partition table, ready for another system to be installed on it. The bytes past those headers stay on the disk until they are written over, so a removal is not a secure wipe. A disk whose partition table is not the one the installer writes is refused.

## Other installers in the tree

- `install-cli` is the installer as a command-line program, built on the same disk and block crates and built into the images. No command in this release runs it: the Terminal command `install` goes to the Marketplace installer.
- `capsule_nonos_install` is a console installer that no image carries. Its last four steps print `pending` and write nothing.
- `capsule_installer` installs Marketplace packages into the store. It owns no storage device and never lays out a disk.

## See also

- [What is written](install-to-disk-written.md)
- [Where this comes from](install-to-disk-sources.md)
- [First boot](first-boot.md)
- [Update](update.md)
- [Troubleshooting](troubleshooting.md)
- [Storage drivers](../drivers/storage/README.md)
- [Hardware support matrix](../hardware/MATRIX.md)
- [Device secrets and keys](../security/device-secrets-and-keys.md)
