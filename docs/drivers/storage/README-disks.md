# Storage drivers: from a disk to the NONOS disk

This page covers how a disk is found and accepted as the NONOS disk, what
the console shows on the way, the disk layout, and the sector sizes it
accepts.

## How a disk becomes the NONOS disk

The kernel block layer keeps the disk whose partition table holds the partition the loader was read from, as the loader recorded it ([`src/hardware/block_device/select.rs:33-45`](../../../src/hardware/block_device/select.rs#L33-L45 "selected"), `selected`). It asks the drivers in turn, the stick, NVMe, SATA, the block-wire drivers, then each virtio-blk instance ([`src/hardware/block_device/boot_groups.rs:17-19`](../../../src/hardware/block_device/boot_groups.rs#L17-L19 "NVMe")), and on a boot through USB it asks only sticks, otherwise only the other disks ([`src/hardware/block_device/boot_rule.rs:26-28`](../../../src/hardware/block_device/boot_rule.rs#L26-L28 "asks"), `asks`). When no disk holds that partition, another NONOS disk is kept only when the loader neither came through USB nor read the store from the disk it named; otherwise nothing is kept and the copy the loader holds answers reads ([`src/hardware/block_device/settle.rs:33-50`](../../../src/hardware/block_device/settle.rs#L33-L50 "settle"), `settle`).

The cost falls on machines with an xHCI controller: every disk waits while `driver.usb_msc0` looks for a stick. With no stick plugged in, that look ends once the ports have had 1.5 s to report a device (`userland/capsule_driver_usb_msc/src/scan/scanner.rs:38-44`, `SETTLE_MS`).

For each disk the layer checks three things ([`src/hardware/block_device/identify.rs:31-51`](../../../src/hardware/block_device/identify.rs#L31-L51 "identify"), `identify`):

1. The disk is larger than 256 sectors (`src/hardware/block_device/identify.rs:46-48`, `STORE_LBA`).
2. The disk is addressable in 512-byte sectors ([`src/hardware/block_device/fit.rs:24-26`](../../../src/hardware/block_device/fit.rs#L24-L26 "sectors_fit"), `sectors_fit`).
3. LBA 256 starts with `NONOSTR1`, the header of the [package store](../../overview/glossary-linux-personality.md#package-store), or LBA 245760 starts with `NONOSDP1`, the [disk plan](../../overview/glossary-claim-epoch.md#disk-plan) ([`src/hardware/block_device/identify.rs:27-31`](../../../src/hardware/block_device/identify.rs#L27-L31 "NONOSDP1"), `STORE_MAGIC`, `PLAN_MAGIC`).

Where a GPT names a NONOS store and plan, they are looked for there instead of at LBA 256 and 245760. The internal SSD of an Apple silicon Mac holds macOS, so on it nothing but its table counts: with no table, two damaged headers, a table in sectors beside one in blocks, or anything but one store, one plan and one data partition, it is not the NONOS disk ([`src/hardware/block_device/identify.rs:33`](../../../src/hardware/block_device/identify.rs#L33 "identify"), `identify`). That rule is tested on images in memory; no NONOS run has read such an SSD.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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

The first disk that passes is kept for the rest of the boot. A driver that cannot answer yet stops the search instead of letting a later disk win, so reads and writes never split across two disks ([`src/hardware/block_device/found.rs:31`](../../../src/hardware/block_device/found.rs#L31 "Refused"), `Found::Refused`). The disk plan sits at `PLAN_LBA`, 120 MiB in ([`src/fs/blockfs_volume/plan_types.rs:37-39`](../../../src/fs/blockfs_volume/plan_types.rs#L37-L39 "PLAN_LBA"), `PLAN_LBA`).

Writes go through one call. Where the table names a data partition, a write must lie wholly inside the store, the plan or the data partition, as the table gave them when the disk was kept ([`src/hardware/block_device/write_window.rs:33`](../../../src/hardware/block_device/write_window.rs#L33 "allows"), `allows`); Kani proves that rule for every sector and length. The internal SSD of an Apple silicon Mac is only read until the loader names one of its partitions as the one this boot came from ([`src/hardware/block_device/write.rs:36`](../../../src/hardware/block_device/write.rs#L36 "write"), `write`). No loader of NONOS on such a Mac names one yet.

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

The sector numbers come from [`userland/nonos_disk_map/src/places.rs:40-65`](../../../userland/nonos_disk_map/src/places.rs#L40-L65 "STORE_BASE_LBA") (`STORE_BASE_LBA`, `KEY_LBA`, `DATA_FLOOR`), and the place of the [ESP](../../overview/glossary-dma-pool.md#esp) from [`userland/nonos_disk/src/layout/plan.rs:61-69`](../../../userland/nonos_disk/src/layout/plan.rs#L61-L69 "esp_end") (`esp_end`). The ESP grows past 1 GiB, in whole MiB, only for an image that does not fit in one. The [data volume](../../overview/glossary-claim-epoch.md#data-volume) starts at or above 128 MiB. The smallest disk the installer takes is 2177 MiB: the 128 MiB below the data floor, a 1 GiB data volume, the 1 GiB ESP and 1 MiB for the backup table ([`userland/nonos_disk/src/layout/sizes.rs:39`](../../../userland/nonos_disk/src/layout/sizes.rs#L39 "DATA_FLOOR"), `MIN_DISK_SECTORS`).

A disk plan whose volume base and size are both 0 belongs to a live stick: the volume stays in RAM and nothing of the machine is written to the stick ([`src/fs/blockfs_volume/plan_types.rs:57-60`](../../../src/fs/blockfs_volume/plan_types.rs#L57-L60 "is_live"), `is_live`).

## Sector sizes

Every caller in NONOS addresses 512-byte sectors, and a disk whose blocks cannot be mapped onto them is passed over by name in the log ([`src/hardware/block_device/fit.rs:24-26`](../../../src/hardware/block_device/fit.rs#L24-L26 "sectors_fit"), `sectors_fit`). What each driver maps:

- NVMe: namespaces of 512 or 4096-byte LBAs. The NVMe client of the kernel reads a 4096-byte LBA whole and writes part of one by reading it, patching it and writing it back ([`src/hardware/nvme_capsule/client/write_blocks.rs:39-47`](../../../src/hardware/nvme_capsule/client/write_blocks.rs#L39-L47 "write_blocks"), `write_blocks`).
- SATA: 512-byte logical sectors only ([`userland/capsule_driver_ahci/src/identity/refusal.rs:26-27`](../../../userland/capsule_driver_ahci/src/identity/refusal.rs#L26-L27 "SectorSize"), `SectorSize`).
- USB: logical blocks of 512, 1024, 2048 or 4096 bytes ([`userland/capsule_driver_usb_msc/src/span/mod.rs:29-36`](../../../userland/capsule_driver_usb_msc/src/span/mod.rs#L29-L36 "sectors_per_block"), `sectors_per_block`).
- eMMC: 512-byte sectors ([`userland/capsule_driver_ahci/src/constants/ata.rs:35-37`](../../../userland/capsule_driver_ahci/src/constants/ata.rs#L35-L37 "SECTOR_SIZE"), `SECTOR_SIZE`).
- virtio-blk: 512-byte sectors ([`userland/capsule_driver_virtio_blk/src/constants/queue.rs:29-30`](../../../userland/capsule_driver_virtio_blk/src/constants/queue.rs#L29-L30 "SECTOR_SIZE"), `SECTOR_SIZE`).
