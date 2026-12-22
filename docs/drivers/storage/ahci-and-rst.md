# AHCI SATA and Intel RST

What the SATA capsule `driver.ahci0` drives, what it does with an Intel controller in RST mode, and what it refuses.

## What it drives

The [capsule](../../overview/glossary-boot-root-record.md#capsule) takes a PCI function as an AHCI controller by its ids ([`userland/capsule_driver_ahci/src/discover/rule.rs:49-64`](../../../userland/capsule_driver_ahci/src/discover/rule.rs#L49-L64 "is_ahci_function"), `is_ahci_function`):

- any SATA controller, class 01h subclass 06h, whatever its prog-if;
- an Intel controller of class 01h subclass 04h (RAID), which is how Intel RST "RAID On" presents an AHCI controller with its ABAR in BAR5;
- never an Intel VMD, which reports the RAID subclass too but is a PCI domain, not a disk controller ([`userland/capsule_driver_ahci/src/discover/rule.rs:38-46`](../../../userland/capsule_driver_ahci/src/discover/rule.rs#L38-L46 "INTEL_VMD_DEVICE_IDS"), `INTEL_VMD_DEVICE_IDS`).

Its register block, the ABAR in BAR5, must be a memory BAR that holds the global registers and one port, so the 2 KiB ABAR common on Intel chipsets is enough ([`userland/capsule_driver_ahci/src/discover/rule.rs:31-35`](../../../userland/capsule_driver_ahci/src/discover/rule.rs#L31-L35 "MIN_ABAR_BYTES"), `MIN_ABAR_BYTES`). The inventory of the kernel counts an Intel RAID-mode function as SATA only when its BAR5 is a memory BAR ([`src/hardware/inventory/classify_device.rs:35-43`](../../../src/hardware/inventory/classify_device.rs#L35-L43 "classify_device"), `classify_device`). The capsule walks every controller that matches, in device list order ([`userland/capsule_driver_ahci/src/discover/find.rs:34-36`](../../../userland/capsule_driver_ahci/src/discover/find.rs#L34-L36 "find_ahci"), `find_ahci`).

## Bring-up

- It takes the controller from the firmware with the BIOS/OS handoff: 25 ms, and up to 2 s more when the firmware says it is busy ([`userland/capsule_driver_ahci/src/controller/enable.rs:30-55`](../../../userland/capsule_driver_ahci/src/controller/enable.rs#L30-L55 "take_from_bios"), `take_from_bios`).
- It sets AHCI mode and resets the controller. A reset still running after 1 s leaves the controller alone ([`userland/capsule_driver_ahci/src/controller/enable.rs:29-46`](../../../userland/capsule_driver_ahci/src/controller/enable.rs#L29-L46 "enable_ahci"), `enable_ahci`).
- On every implemented port a COMRESET decides whether a disk is there. The link must come up within 2 s, and the disk must leave BSY within 10 s, time for a spinning disk to spin up ([`userland/capsule_driver_ahci/src/constants/timing.rs:38-44`](../../../userland/capsule_driver_ahci/src/constants/timing.rs#L38-L44 "LINK_TIMEOUT_MS"), `LINK_TIMEOUT_MS`, `DEVICE_READY_MS`).
- A port whose signature names a port multiplier, an ATAPI device or an enclosure bridge is skipped. Disks behind a port multiplier are not served ([`userland/capsule_driver_ahci/src/setup/say_skipped.rs:27-42`](../../../userland/capsule_driver_ahci/src/setup/say_skipped.rs#L27-L42 "say_skipped"), `say_skipped`).
- Every command completion is polled, so a controller with no routed interrupt line is served all the same ([`userland/capsule_driver_ahci/src/discover/candidate.rs:32-37`](../../../userland/capsule_driver_ahci/src/discover/candidate.rs#L32-L37 "irq_line"), `irq_line`).

## Which disk it serves

One capsule serves one disk. Of the disks that came up, it serves the one that carries NONOS, the package store header at LBA 256 or the disk plan at LBA 245760, on the lowest controller and port. With none, it serves the lowest disk that came up, which is the blank target of the installer ([`userland/capsule_driver_ahci/src/choose/pick.rs:24-34`](../../../userland/capsule_driver_ahci/src/choose/pick.rs#L24-L34 "choose"), `choose`). A second SATA disk on the machine is not served in this release.

A disk must offer ([`userland/capsule_driver_ahci/src/identity/refusal.rs:19-29`](../../../userland/capsule_driver_ahci/src/identity/refusal.rs#L19-L29 "Refusal"), `Refusal`):

- the 48-bit address feature set, supported and enabled;
- 512-byte logical sectors;
- a capacity above 0 and below 2^48 sectors.

The capsule sends four ATA commands: IDENTIFY DEVICE, READ DMA EXT, WRITE DMA EXT and FLUSH CACHE EXT ([`userland/capsule_driver_ahci/src/constants/ata.rs:17-20`](../../../userland/capsule_driver_ahci/src/constants/ata.rs#L17-L20 "ATA_IDENTIFY"), `ATA_IDENTIFY`). It has no NCQ, no TRIM and no SMART. One request moves at most 64 sectors, 32 KiB ([`userland/capsule_driver_ahci/src/constants/ata.rs:36-41`](../../../userland/capsule_driver_ahci/src/constants/ata.rs#L36-L41 "MAX_SECTORS"), `MAX_SECTORS`). One command may take 30 s, after which the port is recovered with a COMRESET ([`userland/capsule_driver_ahci/src/constants/timing.rs:68`](../../../userland/capsule_driver_ahci/src/constants/timing.rs#L68 "COMMAND_MS"), `COMMAND_MS`). The reply still reaches the kernel inside its own 35 s wait ([`src/services/lifecycle/reply_wait.rs:30`](../../../src/services/lifecycle/reply_wait.rs#L30 "SLOW_BUDGET_MS"), `SLOW_BUDGET_MS`).

## Intel RST

With Intel Rapid Storage Technology (RST) on in firmware, a machine disks reach NONOS in one of three arrangements.

### RAID On with SATA disks

The controller reports the RAID subclass, but it is a standard AHCI controller with its ABAR in BAR5, so NONOS binds it as one ([`src/hardware/inventory/classify_storage.rs:30-37`](../../../src/hardware/inventory/classify_storage.rs#L30-L37 "SUBCLASS_RAID"), `classify_storage`). The capsule does not read RST metadata, so a RAID volume made of several disks is not supported: to NONOS each member is a separate raw disk, and the capsule serves one disk.

### NVMe drives hidden behind the SATA controller

In RAID mode RST can remap an NVMe drive behind the ABAR of the SATA controller, and the NVMe function then disappears from PCI. The capsule reads the remap registers when the ABAR is 512 KiB or more: VSCAP at 0xA4, REMAP_CAP at 0x800, and a class code at 0x880 for each of three slots, 0x80 apart ([`userland/capsule_driver_ahci/src/controller/remap.rs:39-57`](../../../userland/capsule_driver_ahci/src/controller/remap.rs#L39-L57 "may_remap"), `may_remap`). When VSCAP bit 0 is set, each slot marked in REMAP_CAP whose class code is NVMe counts as one hidden drive ([`userland/capsule_driver_ahci/src/controller/remap.rs:46-57`](../../../userland/capsule_driver_ahci/src/controller/remap.rs#L46-L57 "remapped_nvme"), `remapped_nvme`). NONOS does not drive the hidden drives.

The capsule writes `Intel RST hides N NVMe drive(s) behind this controller; set the firmware SATA mode to AHCI` with `mk_debug` ([`userland/capsule_driver_ahci/src/setup/remap.rs:27-49`](../../../userland/capsule_driver_ahci/src/setup/remap.rs#L27-L49 "say_remapped"), `say_remapped`), but `driver.ahci0` holds no Debug [capability](../../overview/glossary-boot-root-record.md#capability) ([`src/hardware/ahci_capsule/spawn.rs:55-61`](../../../src/hardware/ahci_capsule/spawn.rs#L55-L61 "requested_caps"), `requested_caps`), so in this release that line, like every other line the capsule writes, does not reach the [serial console](../../overview/glossary-rollback-index.md#serial-console). The message of the installer below is what a person sees.

### Intel VMD

With VMD on, the NVMe drives sit in a PCI domain of their own, which the kernel brings up itself. The SATA capsule never binds a VMD; see [Intel VMD](vmd.md).

## What to change in firmware setup

When the installer finds no disk and an Intel RST or VMD controller is on the bus, it shows `Intel RST/VMD is on: set the BIOS storage mode to AHCI (or turn VMD off), then boot this stick again.` It adds that a Windows already on the computer may need switching to AHCI first, or it will not start after the change ([`userland/capsule_install/src/install/ui/screens/disks.rs:37-38`](../../../userland/capsule_install/src/install/ui/screens/disks.rs#L37-L38 "RAID_WHY"), `RAID`, `RAID_WHY`). The message appears only when no disk was found, because a disk found means the firmware already lets NONOS reach one ([`userland/nonos_blk_client/src/disks/survey_count.rs:31-36`](../../../userland/nonos_blk_client/src/disks/survey_count.rs#L31-L36 "raid_hides_disks"), `raid_hides_disks`).

Firmware names this setting differently from one machine to the next; the installer calls it the storage mode.

## Access and capabilities

The capsule serves `driver.ahci0` on service [endpoint](../../overview/glossary-dma-pool.md#endpoint) 4216 ([`userland/capsule_driver_ahci/Capsule.mk:14`](../../../userland/capsule_driver_ahci/Capsule.mk#L14 "CAPSULE_SERVICE_ENDPOINT"), `CAPSULE_SERVICE_ENDPOINT`). Its operations are health check, controller info, port list, capacity, read, write, flush and identify ([`userland/capsule_driver_ahci/src/protocol/ops.rs:26-32`](../../../userland/capsule_driver_ahci/src/protocol/ops.rs#L26-L32 "OP_IDENTIFY"), `OP_IDENTIFY`). Every operation but the health check answers only the client of the kernel and a holder of `StoreWrite` ([`userland/capsule_driver_ahci/src/server/medium_rule.rs:29-33`](../../../userland/capsule_driver_ahci/src/server/medium_rule.rs#L29-L33 "allows"), `allows`).

It holds the capabilities IPC, Memory, Driver, DeviceEnum, Mmio, Irq and Dma, the [capability word](../../overview/glossary-boot-root-record.md#capability-word) 0xF8018 ([`userland/capsule_driver_ahci/Capsule.mk:17-18`](../../../userland/capsule_driver_ahci/Capsule.mk#L17-L18 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`).

eMMC is no longer served by this capsule; `driver.sdhci0` serves it, see [SD cards and eMMC](sd-and-emmc.md).

## How it was verified

- `userland/ahci_link_proofs` is the [proof crate](../../overview/glossary-peer-list.md#proof-crate). It runs the link checks, the disk choice, the IDENTIFY rules, request spans, hostile completion waits, port recovery, the RST remap rule and the VMD refusal on the host, and checks that the VMD list of the capsule matches that of the kernel: 177 tests passed on 2026-12-21.
- No QEMU target names an AHCI device, but the run targets boot the q35 machine, whose own AHCI controller takes each drive given without an interface: the ESP drive ([`mk/40-boot-qemu.mk:18`](../../../mk/40-boot-qemu.mk#L18 "ESP_DIR"), `ESP_DIR`), or the whole stick when `tools/nonos_qemu` boots it with `--stick` ([`tools/nonos_qemu/machine.py:70-74`](../../../tools/nonos_qemu/machine.py#L70-L74 "vnc_secret"), `boot`). No QEMU run of the SATA path is reported for this release.
- Not tested on hardware in this release.

## See also

- [Storage drivers](README.md)
- [NVMe](nvme.md)
- [Intel VMD](vmd.md)
- [SD cards and eMMC](sd-and-emmc.md)
- [Install to disk](../../install/install-to-disk.md)
- [Troubleshooting](../../install/troubleshooting.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
