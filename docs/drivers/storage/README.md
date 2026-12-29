# Storage drivers

Which disks NONOS can read and write, which capsule drives each kind, and how one disk becomes the package store and the data volume.

## What is supported

| Controller | How it is matched | Capsule | State |
|---|---|---|---|
| NVMe SSD | PCI class 01h, subclass 08h, prog-if 02h | `driver.nvme0` | Works. See [NVMe](nvme.md). |
| SATA disk on an AHCI controller | PCI class 01h, subclass 06h; Intel class 01h, subclass 04h | `driver.ahci0` | Works, one disk. See [AHCI and Intel RST](ahci-and-rst.md). |
| NVMe behind an Intel VMD | 13 Intel VMD device ids | kernel PCI layer, then `driver.nvme0` | Partial: in the kernel, not run on hardware or under QEMU. See [Intel VMD](vmd.md). |
| eMMC on an SD host controller | PCI class 08h, subclass 05h | `driver.sdhci0` | Served on the block wire and in every desktop image ([`Cargo.toml:331`](../../../Cargo.toml#L331 "nonos-capsule-driver-sdhci")); not tested on hardware. See [SD cards and eMMC](sd-and-emmc.md). |
| UFS storage | PCI class 01h, subclass 09h | `driver.ufs0` | Written and tested on the host (`userland/ufs_proofs`); in the Standard image ([`Cargo.toml:332`](../../../Cargo.toml#L332 "nonos-capsule-driver-ufs")), not tested on hardware. |
| Realtek PCIe SD card reader | 10ec:5227, 10ec:522a | `driver.rtsx0` | Not supported: source and host proofs only, not in the image. See [SD cards and eMMC](sd-and-emmc.md). |
| USB stick or USB disk | interface class 08h, subclass 06h, protocol 50h | `driver.usb_msc0` | Works on root ports. See [USB mass storage](usb-mass-storage.md). |
| virtio-blk under QEMU | 1af4:1001, 1af4:1042 | `driver.virtio_blk0` | Works. |

virtio-blk has no page of its own. It serves the data disk of a QEMU machine and matches the two ids `VIRTIO_BLK_TRANSITIONAL` and `VIRTIO_BLK_MODERN` ([`userland/capsule_driver_virtio_blk/src/constants/pci.rs:18`](../../../userland/capsule_driver_virtio_blk/src/constants/pci.rs#L18 "VIRTIO_BLK_MODERN")).

Every storage driver is a [capsule](../../overview/glossary-boot-root-record.md#capsule) in ring 3. The PCI drivers take their controller from the [hardware broker](../../overview/glossary-hardware-broker.md#hardware-broker); the USB mass-storage driver reaches its device through the xHCI driver. The kernel block layer decides which disk holds NONOS, and the file system above it reads what is on that disk.

## Who may read and write a disk

Raw sectors hold every partition on a disk, other systems' files among them. The NVMe, SATA and virtio-blk drivers therefore answer only the client of the kernel, which arrives as sender pid 0, and a sender the kernel says holds the `StoreWrite` capability ([`userland/capsule_driver_nvme/src/server/medium_rule.rs:32-36`](../../../userland/capsule_driver_nvme/src/server/medium_rule.rs#L32-L36 "allows"), `allows`). For any other sender the driver asks the kernel with `mk_cap_check` on each request and keeps no answer, so a right cannot outlive the process that held it ([`userland/capsule_driver_nvme/src/server/medium.rs:21-25`](../../../userland/capsule_driver_nvme/src/server/medium.rs#L21-L25 "mk_cap_check"), `CAP_STORE_WRITE`). The SATA driver has the same rule in `userland/capsule_driver_ahci/src/server/medium_rule.rs` and the virtio-blk driver in `userland/capsule_driver_virtio_blk/src/server/acl/rule.rs`. On these three a health check is open to any sender. `StoreWrite` is bit 26 of the capability word ([`abi/caps.toml:32`](../../../abi/caps.toml#L32 "STORE_WRITE"), `STORE_WRITE`).

The USB mass-storage driver serves its block operations to the kernel alone ([`userland/capsule_driver_usb_msc/src/protocol/errno.rs:20-25`](../../../userland/capsule_driver_usb_msc/src/protocol/errno.rs#L20-L25 "E_ACCES"), `E_ACCES`), and the kernel lets no capsule send to it at all ([`src/services/registry/held_table.rs:27-30`](../../../src/services/registry/held_table.rs#L27-L30 "KERNEL_ONLY"), `KERNEL_ONLY`).

## When drivers start and when they give up

The kernel starts a storage driver only when its inventory has seen that kind of controller, and logs `no controller present, not spawned` otherwise ([`src/userspace/init/spawn_plan/device_present.rs:29-35`](../../../src/userspace/init/spawn_plan/device_present.rs#L29-L35 "feature"), `present`). The SATA capsule also starts for an Intel eMMC host ([`src/userspace/init/spawn_plan/drivers_storage.rs:41-56`](../../../src/userspace/init/spawn_plan/drivers_storage.rs#L41-L56 "present"), `spawn_ahci`). The USB mass-storage driver starts wherever there is an xHCI controller, because a stick is known only after USB enumeration ([`src/userspace/init/spawn_plan/drivers_usb.rs:62-74`](../../../src/userspace/init/spawn_plan/drivers_usb.rs#L62-L74 "present"), `spawn_usb_msc`).

The NVMe, SATA and virtio-blk drivers share one bring-up schedule. A driver that finds no controller exits with code 2 before claiming anything. A driver whose controller fails to come up tries 7 times, sleeping 100 ms after the first failure and doubling up to 3200 ms, then exits with code 6 ([`userland/libc/src/bringup/policy.rs:31-42`](../../../userland/libc/src/bringup/policy.rs#L31-L42 "EXIT_ABSENT"), `BRINGUP_ATTEMPTS`, `EXIT_ABSENT`, `EXIT_GAVE_UP`). Each failed try releases what it claimed, so the next one can claim the controller again. A controller that comes up with no disk behind it is given back and the driver exits with code 3, `EXIT_EMPTY`, not 2: the SATA driver at the first walk on which every port said it holds no disk, an answer no later try changes, while a port still coming up keeps the tries (`userland/capsule_driver_ahci/src/exit_code.rs`, `exit_code`, `settled`), and the virtio-scsi, PVSCSI, BusLogic, MPT, PIIX IDE and Hyper-V storvsc drivers when their scan found none ([`userland/capsule_driver_virtio_scsi/src/main.rs:61`](../../../userland/capsule_driver_virtio_scsi/src/main.rs#L61 "EXIT_EMPTY"), [`userland/capsule_driver_pvscsi/src/main.rs:63`](../../../userland/capsule_driver_pvscsi/src/main.rs#L63 "EXIT_EMPTY"), [`userland/capsule_driver_buslogic/src/main.rs:65`](../../../userland/capsule_driver_buslogic/src/main.rs#L65 "EXIT_EMPTY"), [`userland/capsule_driver_mpt/src/main.rs:67`](../../../userland/capsule_driver_mpt/src/main.rs#L67 "EXIT_EMPTY"), [`userland/capsule_driver_piix_ide/src/main.rs:60`](../../../userland/capsule_driver_piix_ide/src/main.rs#L60 "EXIT_EMPTY"), [`userland/capsule_driver_storvsc/src/main.rs:62`](../../../userland/capsule_driver_storvsc/src/main.rs#L62 "EXIT_EMPTY")).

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
| `driver.usb_msc0` | `userland/usb_msc_proofs`: 136 tests and clippy pass, 2026-12-21 | boot matrix cells with 512 and 4096-byte sticks | not tested in this release |
| `driver.virtio_blk0` | `userland/virtio_blk_proofs`, 13 tests pass | `virtio-blk-pci` data disk | does not apply |

`make boot-install` attaches the blank NVMe target through `tools/nonos_qemu` ([`tools/nonos_qemu/machine.py:87-103`](../../../tools/nonos_qemu/machine.py#L87-L103 "disks"), `disks`). The virtio-blk disk is `QEMU_BLK` in [`mk/10-qemu.mk:76-78`](../../../mk/10-qemu.mk#L76-L78 "QEMU_BLK").

The installer writing to an internal NVMe disk and booting from it: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

## Parts

- [How a disk becomes the NONOS disk, what the console shows, the layout and sector sizes](README-disks.md)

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
