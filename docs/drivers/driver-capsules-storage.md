# Driver capsules: storage

The 13 storage driver capsules in the tree: SATA, NVMe, SD and eMMC, UFS, USB mass storage, and the disk controllers of virtual machines. Every disk driver the kernel spawns, except USB storage, checks each sender for itself instead of being held to a list, so a capsule without the store write capability cannot reach a disk through it ([`userland/kernel_proofs/src/ipc_held_tests/classified.rs:27-28`](../../userland/kernel_proofs/src/ipc_held_tests/classified.rs#L27-L28 "GATED_IN_DRIVER")). Part of [Driver capsules and images](driver-capsules.md).

## The drivers

| Capsule | Device class | Feature | In `microkernel-full-gui` | README |
|---|---|---|---|---|
| `capsule_driver_ahci` | SATA: AHCI, Intel RST | [`Cargo.toml:332`](../../Cargo.toml#L332 "nonos-capsule-driver-ahci") | [`Cargo.toml:332`](../../Cargo.toml#L332 "nonos-capsule-driver-ahci") | [README](../../userland/capsule_driver_ahci/README.md) |
| `capsule_driver_nvme` | NVMe | [`Cargo.toml:374`](../../Cargo.toml#L374 "nonos-capsule-driver-nvme") | [`Cargo.toml:374`](../../Cargo.toml#L374 "nonos-capsule-driver-nvme") | [README](../../userland/capsule_driver_nvme/README.md) |
| `capsule_driver_sdhci` | SD host, Intel eMMC | [`Cargo.toml:333`](../../Cargo.toml#L333 "nonos-capsule-driver-sdhci") | [`Cargo.toml:333`](../../Cargo.toml#L333 "nonos-capsule-driver-sdhci") | [README](../../userland/capsule_driver_sdhci/README.md) |
| `capsule_driver_rtsx` | SD card reader: Realtek PCIe | none ([`userland/capsule_driver_rtsx/Capsule.mk:28`](../../userland/capsule_driver_rtsx/Capsule.mk#L28 "CAPSULE_NOT_IN_IMAGE")) | no | [README](../../userland/capsule_driver_rtsx/README.md) |
| `capsule_driver_ufs` | UFS host (UFSHCI) | [`Cargo.toml:334`](../../Cargo.toml#L334 "nonos-capsule-driver-ufs") | [`Cargo.toml:334`](../../Cargo.toml#L334 "nonos-capsule-driver-ufs") | [README](../../userland/capsule_driver_ufs/README.md) |
| `capsule_driver_usb_msc` | USB mass storage | [`Cargo.toml:312`](../../Cargo.toml#L312 "nonos-capsule-driver-usb-msc") | [`Cargo.toml:312`](../../Cargo.toml#L312 "nonos-capsule-driver-usb-msc") | [README](../../userland/capsule_driver_usb_msc/README.md) |
| `capsule_driver_virtio_blk` | Block: virtio | [`Cargo.toml:305`](../../Cargo.toml#L305 "nonos-capsule-driver-virtio-blk") | [`Cargo.toml:305`](../../Cargo.toml#L305 "nonos-capsule-driver-virtio-blk") | [README](../../userland/capsule_driver_virtio_blk/README.md) |
| `capsule_driver_virtio_scsi` | SCSI: virtio | [`Cargo.toml:369`](../../Cargo.toml#L369 "nonos-capsule-driver-virtio-scsi") | [`Cargo.toml:369`](../../Cargo.toml#L369 "nonos-capsule-driver-virtio-scsi") | [README](../../userland/capsule_driver_virtio_scsi/README.md) |
| `capsule_driver_pvscsi` | SCSI: VMware paravirtual | [`Cargo.toml:370`](../../Cargo.toml#L370 "nonos-capsule-driver-pvscsi") | [`Cargo.toml:370`](../../Cargo.toml#L370 "nonos-capsule-driver-pvscsi") | [README](../../userland/capsule_driver_pvscsi/README.md) |
| `capsule_driver_buslogic` | SCSI: BusLogic MultiMaster | [`Cargo.toml:371`](../../Cargo.toml#L371 "nonos-capsule-driver-buslogic") | [`Cargo.toml:371`](../../Cargo.toml#L371 "nonos-capsule-driver-buslogic") | [README](../../userland/capsule_driver_buslogic/README.md) |
| `capsule_driver_mpt` | SCSI: LSI Fusion-MPT | [`Cargo.toml:372`](../../Cargo.toml#L372 "nonos-capsule-driver-mpt") | [`Cargo.toml:372`](../../Cargo.toml#L372 "nonos-capsule-driver-mpt") | [README](../../userland/capsule_driver_mpt/README.md) |
| `capsule_driver_piix_ide` | IDE: Intel PIIX3, PIIX4 | [`Cargo.toml:368`](../../Cargo.toml#L368 "nonos-capsule-driver-piix-ide") | [`Cargo.toml:368`](../../Cargo.toml#L368 "nonos-capsule-driver-piix-ide") | [README](../../userland/capsule_driver_piix_ide/README.md) |
| `capsule_driver_storvsc` | SCSI: Hyper-V synthetic | [`Cargo.toml:366`](../../Cargo.toml#L366 "nonos-capsule-driver-storvsc") | no | [README](../../userland/capsule_driver_storvsc/README.md) |

Eleven of the 13 are in `microkernel-full-gui`. `capsule_driver_rtsx` has no feature and sets `CAPSULE_NOT_IN_IMAGE`; storvsc builds only through its own profile ([`Cargo.toml:1043`](../../Cargo.toml#L1043 "microkernel-driver-storvsc")).

## Who may reach a disk

The host test `every_driver_the_kernel_spawns_is_classified` accepts a spawned driver that is not held only when it is on one of its lists of drivers that gate their medium themselves. `GATED_IN_DRIVER` names five, `driver.nvme0`, `driver.ahci0`, `driver.virtio_blk0`, `driver.sdhci0` and `driver.ufs0` ([`classified.rs:27-28`](../../userland/kernel_proofs/src/ipc_held_tests/classified.rs#L27-L28 "GATED_IN_DRIVER")), and `GATED_IN_VM` six, the PIIX IDE, virtio SCSI, PVSCSI, BusLogic, MPT and storvsc controllers ([`classified.rs:32-33`](../../userland/kernel_proofs/src/ipc_held_tests/classified.rs#L32-L33 "GATED_IN_VM")). The NVMe driver, for example, asks `mk_cap_check` for `StoreWrite` ([`userland/capsule_driver_nvme/src/server/medium.rs:30-31`](../../userland/capsule_driver_nvme/src/server/medium.rs#L30-L31 "mk_cap_check")). USB storage is held instead, to no capsule: only the kernel sends to `driver.usb_msc0` ([`src/services/registry/held_table.rs:39`](../../src/services/registry/held_table.rs#L39 "KERNEL_ONLY")).

Every storage driver is in the image because which disk a machine keeps NONOS on is not known at build time, ([`src/userspace/init/spawn_plan/device_present.rs:19-20`](../../src/userspace/init/spawn_plan/device_present.rs#L19-L20 "storage")). The AHCI, NVMe, UFS, virtio-blk and SDHCI spawns start their driver only when the boot scan found the controller ([`drivers_storage.rs:41`](../../src/userspace/init/spawn_plan/drivers_storage.rs#L41 "StorageAhci"), [`drivers_storage.rs:67`](../../src/userspace/init/spawn_plan/drivers_storage.rs#L67 "StorageNvme"), [`drivers_ufs.rs:23`](../../src/userspace/init/spawn_plan/drivers_ufs.rs#L23 "StorageUfs"), [`drivers_virtio_io.rs:39`](../../src/userspace/init/spawn_plan/drivers_virtio_io.rs#L39 "StorageVirtioBlk"), [`drivers_sdhci.rs:26`](../../src/userspace/init/spawn_plan/drivers_sdhci.rs#L26 "StorageSdhci")). [Storage drivers](storage/README.md) covers each driver and how one disk becomes the NONOS disk.

## Limits

- The disk confinement rests on the check in each driver; the host test only names the drivers that must make it ([`classified.rs:59-66`](../../userland/kernel_proofs/src/ipc_held_tests/classified.rs#L59-L66 "GATED_IN_DRIVER")).
- No SD card reader driver is in any image: rtsx is built and tested on the host only ([`userland/capsule_driver_rtsx/Capsule.mk:28`](../../userland/capsule_driver_rtsx/Capsule.mk#L28 "CAPSULE_NOT_IN_IMAGE")). See [SD cards and eMMC](storage/sd-and-emmc.md).

## Check it yourself

```
cargo test --manifest-path userland/kernel_proofs/Cargo.toml every_driver_the_kernel_spawns_is_classified
grep -n 'GATED_IN' userland/kernel_proofs/src/ipc_held_tests/classified.rs
grep -rn 'device_present::present' src/userspace/init/spawn_plan/
```
