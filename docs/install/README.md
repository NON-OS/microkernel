# Installing NONOS

This section takes a machine from nothing to NONOS running from a USB stick, and then installed on an internal disk, in the order you do it.

## The path

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
  req[Check requirements] --> img[Get an image]
  img --> usb[Write a USB stick]
  usb --> boot[Boot the stick]
  boot --> setup[Answer setup]
  setup --> inst[Install to disk]
  inst --> disk[Boot the installed disk]
```

1. [Requirements](requirements.md). Check requirements first: an x86_64 processor with UEFI firmware, a USB stick of 2 GB or more, and an NVMe or SATA disk if you want to install. eMMC and UFS disks are listed too; no install onto either is recorded in this release.
2. [Get an image](get-an-image.md). Build and [seal](../overview/glossary-rollback-index.md#seal) `nonos.img` from this source tree.
3. [Write a USB stick](usb-stick.md). Write the image with `make usb` or `dd`, then compare the stick with the image.
4. [Boot modes](boot-modes.md). Boot the stick and pick an entry in the NONOS boot menu: Standard, Hardened, Safe Mode, Air-Gapped, Recovery, Install, DMA protection or Shut down. The first boot of a machine then opens [kernel setup](../boot/kernel-setup.md), which starts with the network off. [What each entry changes](boot-modes-entries.md) and [where it comes from](boot-modes-sources.md) are on their own pages.
5. [First boot](first-boot.md). Answer the fourteen steps of setup, the lock screen passphrase among them. Amnesic keeps nothing; Install opens the installer, which carries your answers to the disk it writes.
6. [Install to disk](install-to-disk.md). Choose a disk and type its confirmation word. The installer lays out the whole disk, writes the boot files, the [store](../overview/glossary-linux-personality.md#store) and the partition table, and reads back every sector it wrote. Then boot the installed disk.
7. [Update](update.md). Move an installed system to a newer release.
8. [Recovery](recovery.md). Boot with no network and no setup, to read an installed system files or start over.
9. [Troubleshooting](troubleshooting.md). What each refusal and error message means, and how to collect logs.

## What to expect

- The stick boots [amnesic](../overview/glossary-amnesic-boot.md#amnesic): nothing reaches the disks of the machine itself unless you choose to install.
- Installing replaces everything on one whole disk, the one you name. NONOS does not share a disk with another system, and the installer is not a secure wipe.
- A disk installed by 0.9.3 or later can be updated in place and keeps its data volume ([Update](update.md)). A disk made before 0.9.3 is installed over, and that erases it.
- Firmware with [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) on starts the loader only if it trusts the NONOS db certificate, so expect to turn Secure Boot off and boot Standard ([Requirements](requirements.md#secure-boot-and-the-tpm)).
- The lock screen passphrase you choose in setup is the login: a boot with one set starts locked.
- The boot menu, setup and the installer are driven from the keyboard.

## Try it in a virtual machine first

With an image sealed, the build boots it under QEMU beside a blank 8 GiB NVMe disk, so you can run the installer without touching real hardware:

```
make boot-install
make boot-installed
```

Not tested in this release.

- `make boot-install` boots the sealed image as every `make boot` does: its [ESP](../overview/glossary-dma-pool.md#esp) as a FAT drive and a virtio data disk made from the image, with a software [TPM](../overview/glossary-stark-proof.md#tpm). It adds the blank disk as NVMe.
- `make boot-installed` boots the disk the installer wrote, alone, which shows the machine starts from what was written.
- Without the signing keys, `make dev-boot QEMU_ARGS=--install-target` does the same with the [development image](../overview/glossary-claim-epoch.md#development-image) from `make dev-image`. `make dev-boot QEMU_ARGS=--installed` then boots what it wrote, since a boot of the installed disk reads no image.

VirtualBox, VMware, Hyper-V and UTM each have a page in [Virtual machines](virtual-machines.md): the settings a guest needs, the image converted to the disk format of each, and what NONOS drives there.

## Where this comes from

- Try it in a virtual machine first
  - A software TPM on every boot, and `--install-target` added for the installer: `QEMU_ARGS` in [`Makefile:136-137`](../../Makefile#L136-L137 "QEMU_ARGS") and [`mk/top/boot.mk:9-14`](../../mk/top/boot.mk#L9-L14 "boot-install").
  - The ESP as a FAT drive, the virtio data disk and the blank NVMe disk, or that disk alone: `disks` in [`tools/nonos_qemu/machine.py:87-103`](../../tools/nonos_qemu/machine.py#L87-L103 "disks").
  - The blank disk is 8 GiB: `INSTALL_TARGET_GB` in [`tools/nonos_qemu/machine.py:23`](../../tools/nonos_qemu/machine.py#L23 "INSTALL_TARGET_GB").
  - The data disk made from the image: `prepare` in [`tools/nonos_qemu/disk.py:181-185`](../../tools/nonos_qemu/disk.py#L181-L185 "prepare").
  - A boot of the installed disk reads no image: `prepare` in [`tools/nonos_qemu/disk.py:181`](../../tools/nonos_qemu/disk.py#L181 "prepare").

## See also

- [Hardware support matrix](../hardware/MATRIX.md)
- [Reporting a machine](../hardware/report.md)
- [Using NONOS](../using/README.md)
- [Building NONOS](../build/README.md)
- [What NONOS protects against](../security/protections-and-limits.md)
