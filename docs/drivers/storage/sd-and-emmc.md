# SD cards and eMMC

What NONOS does with soldered eMMC storage and with SD card readers in this release.

## In short

| Hardware | Matched by | Driver | State |
|---|---|---|---|
| eMMC on an Intel SD host controller | PCI class 08h, subclass 05h, 13 Intel device ids | `driver.sdhci0` | Served on the block wire; not yet tested on hardware since the move, [as below](#emmc); in every desktop image ([`Cargo.toml:1184`](../../../Cargo.toml#L1184 "nonos-capsule-driver-sdhci")) |
| eMMC on another SD host controller | PCI class 08h, subclass 05h, slot type embedded | `driver.sdhci0` | Served only when the capsule was started for a listed Intel host as well |
| SD card or SDIO slot on an Intel SD host controller | 14 Intel device ids | none | Not supported: no SD card driver, and the eMMC driver passes these over by id |
| SD card slot on another SD host controller | slot type not embedded | none | Not supported: no SD card driver |
| Realtek PCIe card reader RTS5227 or RTS522A | 10ec:5227, 10ec:522a | `driver.rtsx0` | Not supported: written, not in the image |
| Other Realtek PCIe card readers | 12 more Realtek ids | none | Not supported |
| USB card reader | USB mass storage, Bulk-Only | `driver.usb_msc0` | Works on root ports |

So an SD card in a built-in PCIe or SDHCI slot cannot be read in this release. An SD card in a USB card reader is served by the USB mass-storage driver.

## eMMC

eMMC is storage soldered to the board. NONOS serves it from the SD host controller [capsule](../../overview/glossary-boot-root-record.md#capsule) `driver.sdhci0`, which took the eMMC code over unchanged from the SATA capsule `driver.ahci0` (`userland/capsule_driver_sdhci/src/emmc/`). The kernel starts it when its inventory sees an Intel eMMC host from `INTEL_EMMC_DEVICE_IDS` (`src/hardware/inventory/emmc.rs`, `src/userspace/init/spawn_plan/drivers_sdhci.rs`). An eMMC on any other SD host is reached only on a machine that also has a listed Intel host.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    Start[driver.sdhci0 starts] --> Hosts[try SDHCI hosts, Intel eMMC first]
    Hosts -->|one comes up| Disk[serves it on the block wire]
    Hosts -->|none| Retry[the attempt fails and is retried]
```

The capsule tries the hosts in discovery order, Intel eMMC ones first, and serves the first whose card comes up, naming the part on the console (`driver.emmc: serving <maker> <product>, OCR 0x...`); the card serial number stays out of the boot log and goes only to the identify reply, which StoreWrite gates. When none gives a disk, the attempt fails and is retried on the shared schedule (`userland/capsule_driver_sdhci/src/served/bring_up.rs`, `bring_up`). The kernel block layer reaches the disk through its block wire client, asked right after SATA (`src/hardware/block_device/wire/`, `Backend::Wire`). The installer disk list, `nonos_blk_client`, still looks for eMMC behind `driver.ahci0`; until it speaks the block wire it does not list the eMMC disk.

### Which hosts

A PCI function of class 08h, subclass 05h with prog-if up to 02h is an SD host controller. The capsule takes ([`userland/capsule_driver_sdhci/src/emmc/pci/classify.rs:34-47`](../../../userland/capsule_driver_sdhci/src/emmc/pci/classify.rs#L34-L47 "classify"), `classify`):

- the 13 Intel eMMC hosts, from Bay Trail to Jasper Lake, first ([`userland/capsule_driver_sdhci/src/emmc/pci/ids.rs:25-41`](../../../userland/capsule_driver_sdhci/src/emmc/pci/ids.rs#L25-L41 "INTEL_EMMC"), `INTEL_EMMC`);
- any other SD host, but only when its slot reports the embedded slot type ([`userland/capsule_driver_sdhci/src/emmc/platform/open/embedded.rs:30-46`](../../../userland/capsule_driver_sdhci/src/emmc/platform/open/embedded.rs#L30-L46 "check_embedded"), `check_embedded`);
- never the 14 Intel SD card and SDIO hosts ([`userland/capsule_driver_sdhci/src/emmc/platform/open/embedded.rs:30-46`](../../../userland/capsule_driver_sdhci/src/emmc/platform/open/embedded.rs#L30-L46 "check_embedded"), `INTEL_NOT_EMMC`).

The kernel start list holds the same 13 Intel ids as the capsule table; `userland/emmc_proofs` holds the two equal.

### How it talks to the card

The host is driven as SDHCI 3.0 or 4.x and the card as JEDEC eMMC 5.1 ([`userland/capsule_driver_sdhci/src/emmc/mod.rs:17-18`](../../../userland/capsule_driver_sdhci/src/emmc/mod.rs#L17-L18 "SDHCI"), `SDHCI`).

- Identification runs at 400 kHz. The card then runs High Speed SDR at 52 or 26 MHz when card and host both take it, and legacy timing at 20 MHz otherwise ([`userland/capsule_driver_sdhci/src/emmc/sdhci/clock.rs:35-42`](../../../userland/capsule_driver_sdhci/src/emmc/sdhci/clock.rs#L35-L42 "HS52_HZ"), `HS52_HZ`).
- The bus is 8, 4 or 1 lines wide, 8 only on a host that offers it: the widest whose EXT_CSD reads back the same ([`userland/capsule_driver_sdhci/src/emmc/mmc/speed/select.rs:29-37`](../../../userland/capsule_driver_sdhci/src/emmc/mmc/speed/select.rs#L29-L37 "widths"), `widths`).
- HS200, HS400 and DDR52 are not attempted. The first two need tuning ([`userland/capsule_driver_sdhci/src/emmc/mmc/speed/select.rs:29-35`](../../../userland/capsule_driver_sdhci/src/emmc/mmc/speed/select.rs#L29-L35 "widths"), `mmc_select_timing`).
- ADMA2 descriptors move the data. Completions are polled, and the INTx pin is turned off (`userland/capsule_driver_sdhci/src/emmc/platform/open/open_host.rs:40-57`, `MK_PCI_CMD_INTX_DISABLE`).
- The descriptor table and the data buffer are each one broker DMA grant, used for the length asked and no more; a grant shorter than asked fails the open as a refused grant before Bus Master is turned on (`userland/capsule_driver_sdhci/src/emmc/platform/dma.rs`, `map`).
- One request moves at most 64 sectors of 512 bytes ([`userland/capsule_driver_sdhci/src/emmc/disk/sizes.rs:20-21`](../../../userland/capsule_driver_sdhci/src/emmc/disk/sizes.rs#L20-L21 "MAX_SECTORS"), `MAX_SECTORS`).

### How it was verified

`userland/emmc_proofs` runs the real bring-up, read, write, flush and recovery against a register-level model of an SDHCI host with an eMMC device behind it ([`userland/emmc_proofs/src/lib.rs:61-65`](../../../userland/emmc_proofs/src/lib.rs#L61-L65 "model"), `model`). It is the [proof crate](../../overview/glossary-peer-list.md#proof-crate) for this path, and also holds the block wire of the capsule to the source of the kernel client; its 146 tests pass, run 2026-12-14. eMMC has not been tested on hardware in this release, and no QEMU target in `mk/` attaches an SD host.

## USB card readers

A USB card reader is a USB mass-storage device, and the one way to read an SD card in this release. `driver.usb_msc0` serves the first logical unit that has a card in it ([`userland/capsule_driver_usb_msc/src/disk/lun.rs:31-40`](../../../userland/capsule_driver_usb_msc/src/disk/lun.rs#L31-L40 "max_lun"), `max_lun`). An empty slot that is not the last unit of the reader is given up at once rather than waited on ([`userland/capsule_driver_usb_msc/src/disk/ready.rs:54-61`](../../../userland/capsule_driver_usb_msc/src/disk/ready.rs#L54-L61 "unit_ready"), `unit_ready`). Plug the reader into a port of the machine, not a hub; see [USB mass storage](usb-mass-storage.md).

## Realtek PCIe card readers

`userland/capsule_driver_rtsx` is a driver for the Realtek RTS5227 (10ec:5227) and RTS522A (10ec:522a) PCIe SD card readers, matched with PCI class FFh ([`userland/capsule_driver_rtsx/src/chip/id.rs:45-55`](../../../userland/capsule_driver_rtsx/src/chip/id.rs#L45-L55 "family"), `family`). It recognises 14 Realtek reader ids, a table its comment takes from the Linux rtsx_pci driver. A reader of the other 12 is named and left alone, rather than driven with the register values of another chip ([`userland/capsule_driver_rtsx/src/chip/id.rs:45-56`](../../../userland/capsule_driver_rtsx/src/chip/id.rs#L45-L56 "family"), `LINUX_IDS`).

What it does: it takes the reader, brings the chip up and looks at the slot every 500 ms. A card that arrives is identified, its size logged and its first block read. A card that fails is powered down until it is reinserted ([`userland/capsule_driver_rtsx/src/serve/run.rs:32-58`](../../../userland/capsule_driver_rtsx/src/serve/run.rs#L32-L58 "LOOK_MS"), `LOOK_MS`; [`userland/capsule_driver_rtsx/src/card/read.rs:35-52`](../../../userland/capsule_driver_rtsx/src/card/read.rs#L35-L52 "read_blocks"), `read_blocks`). It serves no block requests, and the kernel block layer has no backend for it ([`src/hardware/block_device/backend.rs:27-33`](../../../src/hardware/block_device/backend.rs#L27-L33 "Backend"), `Backend`). It holds no IRQ [capability](../../overview/glossary-boot-root-record.md#capability) and polls the reader ([`userland/capsule_driver_rtsx/src/card/read.rs:35-36`](../../../userland/capsule_driver_rtsx/src/card/read.rs#L35-L36 "read_blocks"), `CAPSULE_REQUIRED_CAPS`).

It is not in the image. The driver capsules the build includes are listed in [`mk/20-build.mk:780-799`](../../../mk/20-build.mk#L780-L799 "capsule_driver_virtio_rng"), from `capsule_driver_virtio_rng` to `capsule_driver_nvme`; `capsule_driver_rtsx` is not among them, and no kernel feature or image build step names it. Its pure modules run in `userland/rtsx_proofs`, checked against values the crate takes from the Linux rtsx code and the SD specification; 94 tests pass, run 2026-12-14 ([rtsx_proofs](../../../userland/rtsx_proofs/README.md)).

## The sd capsule is a text tool

`userland/capsule_sd` is not an SD card driver. It is `sd`, the find-and-replace tool from crates.io, signed as a capsule ([`userland/capsule_sd/Capsule.mk:32-34`](../../../userland/capsule_sd/Capsule.mk#L32-L34 "CAPSULE_METADATA"), `CAPSULE_METADATA`).

## See also

- [Storage drivers](README.md)
- [AHCI and Intel RST](ahci-and-rst.md)
- [USB mass storage](usb-mass-storage.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
- [Report a machine](../../hardware/report.md)
