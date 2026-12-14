# Storage drivers

Which disks NONOS can read and write, which capsule drives each kind, and how one disk becomes the package store and the data volume.

## What is supported

| Controller | How it is matched | Capsule | State in 0.9.2 |
|---|---|---|---|
| NVMe SSD | PCI class 01h, subclass 08h, prog-if 02h | `driver.nvme0` | Works. See [NVMe](nvme.md). |
| SATA disk on an AHCI controller | PCI class 01h, subclass 06h; Intel class 01h, subclass 04h | `driver.ahci0` | Works, one disk. See [AHCI and Intel RST](ahci-and-rst.md). |
| NVMe behind an Intel VMD | 13 Intel VMD device ids | kernel PCI layer, then `driver.nvme0` | Partial: in the kernel, not run on hardware or under QEMU. See [Intel VMD](vmd.md). |
| eMMC on an SD host controller | PCI class 08h, subclass 05h | `driver.sdhci0` | Served on the block wire, not tested on hardware, and not in a shipped image: its capsule has no publisher key. See [SD cards and eMMC](sd-and-emmc.md). |
| UFS storage | PCI class 01h, subclass 09h | `driver.ufs0` | Written and tested on the host (`userland/ufs_proofs`); not in a shipped image: its capsule has no publisher key and no image profile turns it on. |
| Realtek PCIe SD card reader | 10ec:5227, 10ec:522a | `driver.rtsx0` | Not supported: source and host proofs only, not in the image. See [SD cards and eMMC](sd-and-emmc.md). |
| USB stick or USB disk | interface class 08h, subclass 06h, protocol 50h | `driver.usb_msc0` | Works on root ports. See [USB mass storage](usb-mass-storage.md). |
| virtio-blk under QEMU | 1af4:1001, 1af4:1042 | `driver.virtio_blk0` | Works. |

virtio-blk has no page of its own. It serves the data disk of a QEMU machine and matches the two ids `VIRTIO_BLK_TRANSITIONAL` and `VIRTIO_BLK_MODERN` ([`userland/capsule_driver_virtio_blk/src/constants/pci.rs:18`](../../../userland/capsule_driver_virtio_blk/src/constants/pci.rs#L18 "VIRTIO_BLK_MODERN")).

Every storage driver is a [capsule](../../overview/glossary-boot-root-record.md#capsule) in ring 3. The PCI drivers take their controller from the [hardware broker](../../overview/glossary-hardware-broker.md#hardware-broker); the USB mass-storage driver reaches its device through the xHCI driver. The kernel block layer decides which disk holds NONOS, and the file system above it reads what is on that disk.

## How a disk becomes the NONOS disk

The kernel block layer asks the drivers in a fixed order and keeps the first disk that carries NONOS: a USB stick first, then NVMe, then SATA or eMMC, then virtio-blk (`src/hardware/block_device/select.rs:39-48`, `ORDER`). The firmware does not tell the kernel which disk it booted, so this order stands in for that answer. A stick goes first because a person who boots from a stick keeps the state of that boot on it.

The cost falls on machines with an xHCI controller: every disk waits while `driver.usb_msc0` looks for a stick. With no stick plugged in, that look ends once the ports have had 1.5 s to report a device (`userland/capsule_driver_usb_msc/src/scan/scanner.rs:38-44`, `SETTLE_MS`).

For each disk the layer checks three things ([`src/hardware/block_device/identify.rs:31-51`](../../../src/hardware/block_device/identify.rs#L31-L51 "identify"), `identify`):

1. The disk is larger than 256 sectors (`src/hardware/block_device/identify.rs:46-48`, `STORE_LBA`).
2. The disk is addressable in 512-byte sectors ([`src/hardware/block_device/fit.rs:24-26`](../../../src/hardware/block_device/fit.rs#L24-L26 "sectors_fit"), `sectors_fit`).
3. LBA 256 starts with `NONOSTR1`, the header of the [package store](../../overview/glossary-linux-personality.md#package-store), or LBA 245760 starts with `NONOSDP1`, the [disk plan](../../overview/glossary-claim-epoch.md#disk-plan) ([`src/hardware/block_device/identify.rs:27-31`](../../../src/hardware/block_device/identify.rs#L27-L31 "NONOSDP1"), `STORE_MAGIC`, `PLAN_MAGIC`).

```mermaid
flowchart TD
    Next[next backend in ORDER] --> Answer{its driver answers}
    Next -->|none left| None[block I/O refused for now]
    Answer -->|not yet| Stop[search stops, asked again on the next read]
    Answer -->|no disk| Next
    Answer -->|a disk| Size{larger than 256 sectors}
    Size -->|no| Next
    Size -->|yes| Fit{addressable in 512-byte sectors}
    Fit -->|no| Next
    Fit -->|yes| Store{NONOSTR1 at LBA 256}
    Store -->|yes| Kept[kept for this boot]
    Store -->|no| Plan{NONOSDP1 at PLAN_LBA}
    Plan -->|yes| Kept
    Plan -->|no| Next
```

The first disk that passes is kept for the rest of the boot. A driver that cannot answer yet stops the search instead of letting a later disk win, so reads and writes never split across two disks ([`src/hardware/block_device/select.rs:65-76`](../../../src/hardware/block_device/select.rs#L65-L76 "Refused"), `Found::Refused`). The disk plan sits at `PLAN_LBA`, 120 MiB in ([`src/fs/blockfs_volume/plan_types.rs:37-39`](../../../src/fs/blockfs_volume/plan_types.rs#L37-L39 "PLAN_LBA"), `PLAN_LBA`).

Until a disk is kept, and for as long as the kept disk is a USB stick, a read that the copy the loader holds in memory can answer is answered from that copy ([`src/hardware/block_device/read.rs:36-52`](../../../src/hardware/block_device/read.rs#L36-L52 "copy_answers"), `copy_answers`). The copy holds the sector of the live plan and the model files it names, in at most 31 ranges ([`src/hardware/block_device/mirror/record.rs:20-21`](../../../src/hardware/block_device/mirror/record.rs#L20-L21 "EXTENTS"), `EXTENTS`). So a live boot opens its volume even from a stick no kernel driver serves.

## What the console shows

The block layer writes its own lines, so they appear whatever the drivers may print:

- one line per disk it asks, repeated only when what it saw changes, for example `[BLOCK] asked NVMe (driver.nvme0): ...` with the sector count and the first eight bytes at LBA 256 ([`src/hardware/block_device/seen.rs:19-34`](../../../src/hardware/block_device/seen.rs#L19-L34 "line"), `line`);
- the disk it keeps, for example `[BLOCK] NONOS disk on NVMe (driver.nvme0)` ([`src/hardware/block_device/announce.rs:24-31`](../../../src/hardware/block_device/announce.rs#L24-L31 "announce"), `announce`);
- with no disk found, `[BLOCK] no disk carries the NONOS store or disk plan yet; block I/O refused` ([`src/hardware/block_device/kept.rs:30-35`](../../../src/hardware/block_device/kept.rs#L30-L35 "TOLD_NONE"), `TOLD_NONE`);
- one `[USB-MSC]` line saying where the stick search stands ([`src/hardware/usb_msc_capsule/report.rs:49-51`](../../../src/hardware/usb_msc_capsule/report.rs#L49-L51 "report_line"), `report_line`).

The drivers' own lines are a different matter. They write to the [serial console](../../overview/glossary-rollback-index.md#serial-console) with `mk_debug`, which needs the Debug [capability](../../overview/glossary-boot-root-record.md#capability). The kernel never grants it to `driver.ahci0` ([`src/hardware/ahci_capsule/spawn.rs:55-61`](../../../src/hardware/ahci_capsule/spawn.rs#L55-L61 "requested_caps"), `requested_caps`), and the spawn grants in `src/hardware/xhci_capsule/spawn.rs`, `src/userspace/capsule_driver_usb_hid/spawn.rs` and `src/userspace/capsule_driver_usb_msc/spawn.rs` leave it out as well. `driver.nvme0` and `driver.virtio_blk0` get it only in an image built with `capsule-serial-debug` ([`src/hardware/nvme_capsule/spawn.rs:55-57`](../../../src/hardware/nvme_capsule/spawn.rs#L55-L57 "requested_caps"), `serial_debug_cap`). The standard, qemu and dev profiles have that feature through `microkernel-desktop-base`; the hardened and air-gapped profiles drop it ([`tools/nix/config.nix:76-78`](../../../tools/nix/config.nix#L76-L78 "debugFeatures"), `debugFeatures`).

## The disk layout

The installer writes a whole disk through `nonos_disk`, and the kernel reads the fixed sectors that `nonos_disk_map` names ([`userland/nonos_disk/src/lib.rs:28-43`](../../../userland/nonos_disk/src/lib.rs#L28-L43 "nonos_disk_map"), `nonos_disk_map`).

| Sectors | GPT partition | What it holds |
|---|---|---|
| 0 to 33 | none | protective MBR and primary GPT |
| 256 to 245759 | `NONOS-STORE` | the package store |
| 245760 | `NONOS-PLAN` | the disk plan |
| 245761 | `NONOS-PLAN` | the key header |
| 262144 up to the ESP | `NONOS-DATA` | the data volume |
| 1 GiB ending at the last MiB boundary before the backup GPT | `NONOS-ESP` | loader, kernel image and `boot.cfg` |

The sector numbers come from [`userland/nonos_disk_map/src/places.rs:40-65`](../../../userland/nonos_disk_map/src/places.rs#L40-L65 "STORE_BASE_LBA") (`STORE_BASE_LBA`, `KEY_LBA`, `DATA_FLOOR`), and the place of the [ESP](../../overview/glossary-dma-pool.md#esp) from [`userland/nonos_disk/src/layout/plan.rs:61-69`](../../../userland/nonos_disk/src/layout/plan.rs#L61-L69 "esp_end") (`esp_end`). The ESP grows past 1 GiB, in whole MiB, only for an image that does not fit in one. The [data volume](../../overview/glossary-claim-epoch.md#data-volume) starts at or above 128 MiB. The smallest disk the installer takes is 2177 MiB: the 128 MiB below the data floor, a 1 GiB data volume, the 1 GiB ESP and 1 MiB for the backup table ([`userland/nonos_disk/src/layout/sizes.rs:38`](../../../userland/nonos_disk/src/layout/sizes.rs#L38 "DATA_FLOOR"), `MIN_DISK_SECTORS`).

A disk plan whose volume base and size are both 0 belongs to a live stick: the volume stays in RAM and nothing of the machine is written to the stick ([`src/fs/blockfs_volume/plan_types.rs:57-60`](../../../src/fs/blockfs_volume/plan_types.rs#L57-L60 "is_live"), `is_live`).

## Sector sizes

Every caller in NONOS addresses 512-byte sectors, and a disk whose blocks cannot be mapped onto them is passed over by name in the log ([`src/hardware/block_device/fit.rs:24-26`](../../../src/hardware/block_device/fit.rs#L24-L26 "sectors_fit"), `sectors_fit`). What each driver maps:

- NVMe: namespaces of 512 or 4096-byte LBAs. The NVMe client of the kernel reads a 4096-byte LBA whole and writes part of one by reading it, patching it and writing it back ([`src/hardware/nvme_capsule/client/write_blocks.rs:39-47`](../../../src/hardware/nvme_capsule/client/write_blocks.rs#L39-L47 "write_blocks"), `write_blocks`).
- SATA: 512-byte logical sectors only ([`userland/capsule_driver_ahci/src/identity/refusal.rs:24-25`](../../../userland/capsule_driver_ahci/src/identity/refusal.rs#L24-L25 "SectorSize"), `SectorSize`).
- USB: logical blocks of 512, 1024, 2048 or 4096 bytes ([`userland/capsule_driver_usb_msc/src/span/mod.rs:29-36`](../../../userland/capsule_driver_usb_msc/src/span/mod.rs#L29-L36 "sectors_per_block"), `sectors_per_block`).
- eMMC: 512-byte sectors ([`userland/capsule_driver_ahci/src/constants/ata.rs:32-34`](../../../userland/capsule_driver_ahci/src/constants/ata.rs#L32-L34 "SECTOR_SIZE"), `SECTOR_SIZE`).
- virtio-blk: 512-byte sectors ([`userland/capsule_driver_virtio_blk/src/constants/queue.rs:29-30`](../../../userland/capsule_driver_virtio_blk/src/constants/queue.rs#L29-L30 "SECTOR_SIZE"), `SECTOR_SIZE`).

## Who may read and write a disk

Raw sectors hold every partition on a disk, other systems' files among them. The NVMe, SATA and virtio-blk drivers therefore answer only the client of the kernel, which arrives as sender pid 0, and a sender the kernel says holds the `StoreWrite` capability ([`userland/capsule_driver_nvme/src/server/medium_rule.rs:32-36`](../../../userland/capsule_driver_nvme/src/server/medium_rule.rs#L32-L36 "allows"), `allows`). For any other sender the driver asks the kernel with `mk_cap_check` on each request and keeps no answer, so a right cannot outlive the process that held it ([`userland/capsule_driver_nvme/src/server/medium.rs:21-25`](../../../userland/capsule_driver_nvme/src/server/medium.rs#L21-L25 "mk_cap_check"), `CAP_STORE_WRITE`). The SATA driver has the same rule in `userland/capsule_driver_ahci/src/server/medium_rule.rs` and the virtio-blk driver in `userland/capsule_driver_virtio_blk/src/server/acl/rule.rs`. On these three a health check is open to any sender. `StoreWrite` is bit 26 of the capability word ([`abi/caps.toml:32`](../../../abi/caps.toml#L32 "STORE_WRITE"), `STORE_WRITE`).

The USB mass-storage driver serves its block operations to the kernel alone ([`userland/capsule_driver_usb_msc/src/protocol/errno.rs:20-25`](../../../userland/capsule_driver_usb_msc/src/protocol/errno.rs#L20-L25 "E_ACCES"), `E_ACCES`), and the kernel lets no capsule send to it at all ([`src/services/registry/held_table.rs:27-30`](../../../src/services/registry/held_table.rs#L27-L30 "KERNEL_ONLY"), `KERNEL_ONLY`).

## When drivers start and when they give up

The kernel starts a storage driver only when its inventory has seen that kind of controller, and logs `no controller present, not spawned` otherwise ([`src/userspace/init/spawn_plan/device_present.rs:29-35`](../../../src/userspace/init/spawn_plan/device_present.rs#L29-L35 "feature"), `present`). The SATA capsule also starts for an Intel eMMC host ([`src/userspace/init/spawn_plan/drivers_storage.rs:41-56`](../../../src/userspace/init/spawn_plan/drivers_storage.rs#L41-L56 "present"), `spawn_ahci`). The USB mass-storage driver starts wherever there is an xHCI controller, because a stick is known only after USB enumeration ([`src/userspace/init/spawn_plan/drivers_usb.rs:62-74`](../../../src/userspace/init/spawn_plan/drivers_usb.rs#L62-L74 "present"), `spawn_usb_msc`).

The NVMe, SATA and virtio-blk drivers share one bring-up schedule. A driver that finds no controller exits with code 2 before claiming anything. A driver whose controller fails to come up tries 7 times, sleeping 100 ms after the first failure and doubling up to 3200 ms, then exits with code 6 ([`userland/libc/src/bringup/policy.rs:31-42`](../../../userland/libc/src/bringup/policy.rs#L31-L42 "EXIT_ABSENT"), `BRINGUP_ATTEMPTS`, `EXIT_ABSENT`, `EXIT_GAVE_UP`). Each failed try releases what it claimed, so the next one can claim the controller again. A controller that comes up with no disk behind it is given back and the driver exits with code 3, `EXIT_EMPTY`, not 2: the SATA driver once no attempt found a disk (`userland/capsule_driver_ahci/src/exit_code.rs`, `exit_code`), and the virtio-scsi, PVSCSI, BusLogic, MPT, PIIX IDE and Hyper-V storvsc drivers when their scan found none ([`userland/capsule_driver_virtio_scsi/src/main.rs:61`](../../../userland/capsule_driver_virtio_scsi/src/main.rs#L61 "EXIT_EMPTY"), [`userland/capsule_driver_pvscsi/src/main.rs:63`](../../../userland/capsule_driver_pvscsi/src/main.rs#L63 "EXIT_EMPTY"), [`userland/capsule_driver_buslogic/src/main.rs:65`](../../../userland/capsule_driver_buslogic/src/main.rs#L65 "EXIT_EMPTY"), [`userland/capsule_driver_mpt/src/main.rs:67`](../../../userland/capsule_driver_mpt/src/main.rs#L67 "EXIT_EMPTY"), [`userland/capsule_driver_piix_ide/src/main.rs:60`](../../../userland/capsule_driver_piix_ide/src/main.rs#L60 "EXIT_EMPTY"), [`userland/capsule_driver_storvsc/src/main.rs:62`](../../../userland/capsule_driver_storvsc/src/main.rs#L62 "EXIT_EMPTY")).

## The disk list of the installer

The installer reaches disks through `nonos_blk_client`, which knows three drivers: NVMe, SATA and virtio-blk ([`userland/nonos_blk_client/src/driver/table.rs:25-32`](../../../userland/nonos_blk_client/src/driver/table.rs#L25-L32 "Driver"), `Driver`). It also looks up `driver.nvme1` to `driver.nvme3` and `driver.ahci1` to `driver.ahci3`, but each driver registers only its `0` name in this release ([`userland/nonos_blk_client/src/driver/table.rs:25-41`](../../../userland/nonos_blk_client/src/driver/table.rs#L25-L41 "Driver"), `service`). USB disks are never offered as install targets.

The list also names a storage controller that should be serving a disk and is not, so it can say why a disk is missing: an Intel RST or VMD controller, or an Intel eMMC host whose driver did not come up ([`userland/nonos_blk_client/src/driver/pci.rs:34-45`](../../../userland/nonos_blk_client/src/driver/pci.rs#L34-L45 "IntelRaid"), `IntelRaid`). The disk the machine booted from, by the record of the loader, is left off the list; one recognised only as a copy of the running loader stays on it but is never a target ([`userland/nonos_blk_client/src/disks/scan.rs:40-45`](../../../userland/nonos_blk_client/src/disks/scan.rs#L40-L45 "survey"), `survey`).

## How each driver is verified

Each [proof crate](../../overview/glossary-peer-list.md#proof-crate) runs the source of the driver itself on the host. The counts are the flake check results for this commit. The QEMU column names the device each setup attaches; none of these QEMU setups has a run reported for this commit.

| Driver | Host proofs | QEMU | Real hardware |
|---|---|---|---|
| `driver.nvme0` | `userland/nvme_proofs`, 81 tests pass | blank `nvme` install target | see below |
| `driver.ahci0`, SATA | `userland/ahci_link_proofs`, 99 tests pass | the AHCI controller of the q35 machine itself, see [AHCI and Intel RST](ahci-and-rst.md#how-it-was-verified) | not tested in this release |
| `driver.sdhci0`, eMMC | `userland/emmc_proofs`, 90 tests pass | none | not tested in this release |
| VMD bring-up | `userland/kernel_proofs`, 388 tests pass for the crate | none | not tested in this release |
| `driver.rtsx0` | `userland/rtsx_proofs`, 94 tests pass (2026-12-14) | none | not tested in this release |
| `driver.usb_msc0` | `userland/usb_msc_proofs`: its check fails on this commit at the clippy step | boot matrix cells with 512 and 4096-byte sticks | not tested in this release |
| `driver.virtio_blk0` | `userland/virtio_blk_proofs`, 13 tests pass | `virtio-blk-pci` data disk | does not apply |

`make boot-install` attaches the blank NVMe target through `tools/nonos_qemu` ([`tools/nonos_qemu/machine.py:87-103`](../../../tools/nonos_qemu/machine.py#L87-L103 "disks"), `disks`). The virtio-blk disk is `QEMU_BLK` in [`mk/10-qemu.mk:61-63`](../../../mk/10-qemu.mk#L61-L63 "QEMU_BLK").

The installer writing to an internal NVMe disk and booting from it: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

## See also

- [The driver model](../README.md)
- [Broker API](../broker-api.md)
- [NVMe](nvme.md)
- [AHCI and Intel RST](ahci-and-rst.md)
- [Intel VMD](vmd.md)
- [SD cards and eMMC](sd-and-emmc.md)
- [USB mass storage](usb-mass-storage.md)
- [USB and the xHCI host controller](../usb/README.md)
- [Install to disk](../../install/install-to-disk.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
- [Hardware broker](../../kernel/hardware-broker.md)
