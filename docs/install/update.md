# Update

How to move an installed NONOS to a newer release, what carries over, and what the TPM changes on the way.

## Two ways to update

From 0.9.3 the installer can update an installed NØNOS in place and keep its encrypted [data volume](../overview/glossary-claim-epoch.md#data-volume). It rewrites the boot partition and the [store](../overview/glossary-linux-personality.md#store), and on a disk installed with toolchains their partition, and nothing else. Where it cannot keep the data, it installs over the old system as before: a whole new disk from the running image, the old data volume erased. There are still no A/B system slots, and the Marketplace installs programs into the store, never the system itself. The kernel boot slots feed the anonymous device proof, and are not an update mechanism.

The installer offers the update when the disk is laid out as the installer lays one out and the new release can open its data volume:

- a data volume kept by a passphrase can be kept at once;
- a data volume kept by the TPM under the release-approved chain can be kept once the installed system has prepared it, as the next section says;
- a data volume kept by a TPM key bound to its own kernel cannot be kept. That is how releases before 0.9.3 keyed a volume with no passphrase, and the Confirm screen says `It holds NØNOS keyed to its own kernel: its data cannot be kept.`

How a prepared volume opens under the next release is in [Measured boot and the TPM](../security/measured-boot-and-tpm.md).

## Update and keep your data

1. Start your installed NØNOS, type `open install` in a Terminal ([`userland/capsule_terminal/src/command/builtin/nox/run.rs:33`](../../userland/capsule_terminal/src/command/builtin/nox/run.rs#L33 "launch_named"); `install` alone is the package command), and press P on the first screen, beside `Prepare this computer for an update`. The row is there only on a boot from an installed disk. When it says `Ready. Restart from the new NØNOS stick and choose Update NØNOS (keep my data). Until you do, your data volume opens without the bootloader check for one start.`, go on. A data volume kept by a passphrase answers `Your data is kept by a passphrase: nothing to prepare.`, and needs nothing more.
2. Get the newer image and write it to a stick ([Get an image](get-an-image.md), [Write a USB stick](usb-stick.md)).
3. Boot the stick and choose `Install NØNOS` in the boot menu ([Boot modes](boot-modes.md)), and answer setup ([First boot](first-boot.md)). An update carries the answers of the disk itself when it has them, and these when it does not.
4. On the Disks screen choose the disk that holds the old system. Its row says `Now: NØNOS installed`.
5. The Confirm screen, titled `Update this disk`, names the disk and says `It holds NØNOS. Your data volume and its key are kept.` Under it are two rows: `Update NØNOS (keep my data)`, lit, and `Erase everything and install`. Up and Down move between them, and each move clears what you typed. Leave the update row lit, read what the plan keeps and what it does not (its `Kept` and `Not kept` lines, the second saying `store apps, settings since setup, the vault of the wallet, Wi-Fi`), type the word of the disk, and press Enter.
6. Let the installer write and read back. The Done screen is titled `Updated`. Remove the stick and restart.

When the data volume is kept under the release-approved chain and was not prepared, the title on the update row is `Data not ready to keep`, and the screen says `To keep your data, start your installed NØNOS, open Install NØNOS, choose Prepare this computer for an update, then start from this stick again.` Nothing can be started from that row. Down lights `Erase everything and install`, which works as on any other disk.

On a NØNOS disk the update cannot keep, there is one way, the install, and the Confirm screen is the one of any other disk, with why the data cannot be kept in its amber block: a key bound to its kernel, no key header, a key this release does not know, a partition table, layout or disk plan other than that of the installer itself, or a boot partition the files of the new release do not fit.

## Install over the old system

Where the update is not offered, or to start afresh, install the newer release over the old one. Boot the stick, choose `Install NØNOS` and answer setup. On the Disks screen choose the disk that holds the old system, and on the Confirm screen, when it shows the two rows, light `Erase everything and install` with Down. The disk then stands on amber, with `It holds NØNOS. Everything on it will be erased for good.` Type the disk word, let the installer write and read back, remove the stick and restart ([Install to disk](install-to-disk.md)).

An update from one release to another is not tested in this release.

## What an update writes

An update writes the new boot files to the existing boot partition in FAT32 format and writes the new store to the existing store partition. It writes nothing to the protective MBR, to either partition table, to the disk plan, to the key header, to the header ring of the data volume or to any other sector of the data volume. The table keeps its disk and partition GUIDs, and the receipt names them. The installer refuses an in-place update when the backup table cannot be read, differs from the primary entries, or has an invalid header.

Before the first write, the installer reads the disk again. Its layout and disk and partition GUIDs must match the confirmed plan, and its data volume must still be ready to keep. The installer flushes the cleared boot records before replacing the payload and flushes the payload before publishing the boot volume.

The writes go in this order. On a disk installed with toolchains, their partition comes first: rewritten from the stick when the running kernel is the one written and the stick lists them, else its list cleared, so no toolchain of the older release is served with the new kernel; the installer says which ([ADR 0024, update](../../adr/0024-toolchains-in-a-verified-region-update.md)). An update adds no toolchain partition to a disk without one. Then the first sectors of the boot partition and the header of the store are cleared; the tables of the boot partition, directories and files go down; the store goes down, its header last; and last of all the first sectors of the boot partition, which make it a volume again. Until that last write no firmware finds a volume to boot there. A write stopped at any point leaves the data volume, the table, the plan and the key header as they were, so the disk still offers the update: choose it again and update it once more to finish, or erase it and install. Escape stops an update until its last write. The read-back reads every sector the update wrote, and no other.

## What carries over

After an update:

- the data volume, with what NØNOS keeps in it (downloaded models and imported files), its key header, the disk plan and the partition table, untouched;
- the answers of setup from the store of the disk itself, which is not encrypted, when they are there and check as the reader of setup itself checks them; otherwise the answers of the running boot, as an install carries them;
- from the running boot, as an install carries them: the wallpapers those answers keep, the files the Linux programs read, and the signed programs the stick carries.

Not carried by an update:

- anything else the old store held: the programs you installed there from the Marketplace, files kept there through the file service, the consent to run installed software, and settings changed after setup;
- the NØNOS wallet account key and recovery words. They are files kept through the file service, and the keyring seals them under a key bound to the kernel, so a new kernel could not open them even if they were carried. Write the recovery words down before you update, and restore the wallet from them ([Wallet](../using/wallet.md));
- remembered Wi-Fi networks. They are sealed under the old kernel, so enter them again;
- nothing is wiped securely. Old store and boot partition bytes past what the update writes stay on the disk until they are written over, as the rest of the disk of an install does ([Install to disk](install-to-disk-written.md#what-is-written)).

After an install over the old system, nothing from the old disk carries over. The installer carries what the running boot holds, and when you boot the stick that is the store of the stick: the kernel keeps the disk the loader was read from, and never another NONOS disk in its place. It carries the answers of setup, the wallpapers they keep, and the signed programs the stick carries. The old store, the programs you installed there from the Marketplace, anything you kept there, and the old data volume are erased with the disk. If an earlier boot of the stick kept its answers, setup does not run, and those answers go to the disk. Answers kept by 0.9.2 or earlier keep everything but the wallpaper: its choice named a picture from the old list of 63, so it reads as `Chip`, the default, with all 19 wallpapers kept ([Settings](../using/settings-security-and-system.md#appearance)).

NONOS has no way to copy files off the old disk first: the file service keeps files in memory and in the NONOS store, and mounts no other file system, and the USB storage driver serves sectors, not files.

## The rollback floor

Every signed kernel carries a [rollback index](../overview/glossary-rollback-index.md#rollback-index): the [seal](../overview/glossary-rollback-index.md#seal) signs it in from `rollback_index` in `nonos.toml`, 1 by default, which that file says to raise only for a security release. Each verified boot raises the machine [TPM](../overview/glossary-stark-proof.md#tpm) [rollback floor](../overview/glossary-peer-list.md#rollback-floor) to the index of the kernel it just booted, and a kernel whose index is below the floor is refused on every entry, under the title `This kernel is older than allowed`.

So on a machine with a TPM:

- Booting a newer release stick once is enough to raise the floor, if that release raised its index. From then on the older system on the disk is refused, so update it or install the newer one.
- There is no way back to an older release on that machine once the floor has passed its index. Clearing the TPM is no way back either: the loader also reads the floor from the key header of its own disk and refuses the older kernel by that record alone. Only a clear and an install that writes the disk anew let an older release start, and the clear loses every key the TPM derives.

Without a TPM the loader keeps no floor. Hardened and Air-Gapped then refuse to boot; every other entry is held to the record on the disk, or notes `Rollback protection is off` when there is none, and an older signed kernel then boots. With a TPM, the floor rises on the boot after the first one in which the new kernel opened the data volume, so an update that never comes up leaves the floor where it was. The disk holds one boot partition, so the kernel before the update is no longer on it; the stick of the older release still starts, and from it the installer can update the disk or install over it ([Start over](recovery.md#start-over)); Hardened and Air-Gapped raise it at once.

## Firmware changes and the data volume

A data volume keyed by a TPM key bound to its kernel, and the key that seals remembered Wi-Fi networks, are derived by the TPM under the boot [PCRs](../overview/glossary-linux-personality.md#pcr) 0, 4, 7 and 9: the firmware code, the boot manager the firmware measured, the Secure Boot policy, and the kernel the loader measured. Nothing of the key is stored, so a change to any of these gives another key:

- after a firmware update, or after turning Secure Boot on or off, such a data volume stays closed and remembered networks read `Sealed before a kernel, firmware or Secure Boot change`;
- a newer kernel opens no volume an older one keyed this way, by design. Which volumes an update keeps is in [Two ways to update](#two-ways-to-update).

A data volume formatted by 0.9.3 on a boot the release approved is keyed another way: its key is random, wrapped under a key the TPM gives a kernel the release approved on this machine firmware, bootloader and Secure Boot state. A signed update keeps it, and the handover a prepare leaves carries it across a new bootloader for one boot. A firmware update or a Secure Boot change still closes it, as it closes the volumes above ([Device secrets and keys](../security/device-secrets-and-keys-storage.md#the-handover)).

The kernel never formats over a volume it cannot open: it leaves it, and a program that asks for it gets EIO while the serial console says `[DATA] refused with EIO: Unopenable`. The line of the kernel itself for this goes to its structured log, which nothing installs in this release, so it does not print. Putting the firmware and the Secure Boot setting back the way they were gives the old key back. Clearing the TPM changes the seed these keys come from, and every such key with it, for good.

An install over the old system is not affected: the installer clears the key header and the volume header ring, so the new system makes a new volume on its first boot. An update clears neither.

## See also

- [Where this comes from](update-sources.md)
- [Install to disk](install-to-disk.md)
- [Recovery](recovery.md)
- [Troubleshooting](troubleshooting.md)
- [Rollback protection](../security/rollback-protection.md)
- [Measured boot and the TPM](../security/measured-boot-and-tpm.md)
- [Release notes for 0.9.2](../release/0.9.2.md)
