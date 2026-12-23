# Hardware coverage map

Which parts that PCs, laptops and servers shipped from 2017 to 2026 NONOS can drive, which it
cannot, and what each gap is. It is the list of what to write and what to boot next; the
[support matrix](MATRIX.md) is the list of what has been shown to work. The engineering
view, with each driver blockers and the procedures per driver, is
[what "booted" means](booted.md).

## How to read it

Each row is a part, or a family that one driver serves, with:

- **Priority.** P0: a common machine cannot boot to a working desktop, or loses its only
  network or disk. P1: common hardware with a driver that has never run on a real part, or a
  driver missing for a common part that has a workaround. P2: less common, or a feature
  short of the whole device. P3: servers and niche parts. A dash: nothing to do but report.
- **How common.** Most machines, common, or servers and niche, among machines of its kind.
- **Ids.** PCI vendor:device in hex, a class code, a USB class or an ACPI id. For a family,
  representative ids rather than every one.
- **Named by the driver.** How many of those ids the match table names of the driver, read
  from the tree. "By class": the driver matches the class code, not ids. "No driver": no
  table in the tree names the part.
- **In Standard.** Whether the Standard image carries the driver: "yes" or "no" by the
  kernel Cargo features, "listed, unsealed" when it is listed but its trust files are not
  committed, "kernel" for kernel code every image has, and "no feature" for a
  driver no build can include.
- **Gap.** What is missing, or what has and has not been shown.

The two columns read from the tree are written by `tools/hardware/coverage.py`
([`coverage_parts.py:49`](../../tools/hardware/coverage_parts.py#L49 "facts")), from [coverage-parts.tsv](coverage-parts.tsv). Change the parts file, run the script
and commit both; `python3 tools/hardware/coverage.py --check` fails while a page is out of
date ([`coverage.py:41`](../../tools/hardware/coverage.py#L41 "argv")). "In Standard" is read from the features `microkernel-full-gui` turns on
([`coverage_facts.py:25`](../../tools/hardware/coverage_facts.py#L25 "STANDARD")).

## The areas

- [Wired Ethernet](coverage-net.md)
- [Wi-Fi](coverage-wifi.md)
- [Storage](coverage-storage.md)
- [USB](coverage-usb.md)
- [Audio](coverage-audio.md)
- [Input, EC and battery](coverage-input.md)
- [Platform and IOMMU](coverage-platform.md)
- [Graphics](coverage-gpu.md)

## The P0 gaps, 25 October 2026

1. **No IOMMU in service.** Firmware with VT-d or AMD-Vi off refuses every claim and the boot
   stops at the splash. Now such a boot stops on the refusal card naming the DMA protection setting;
   once the person sets it in the boot menu, the no-IOMMU posture boots it marked: one disk
   and one display controller unconfined and every other DMA device refused.
2. **Drivers listed and not sealed.** e1000e (Intel I219, the onboard port of most Intel
   machines), igb, sdhci and ufs are in full-gui with no trust files committed, so a sealed
   Standard image cannot carry them until they are sealed; igc (I225/I226) has no
   feature at all. The USB hub driver joined Standard on 25 October. Since then igc joined
   Standard (27 October), and all of these drivers were sealed on 30 October 2026; none
   has run on a real part. On main e1000e, igb and igc are in full-gui
   ([`Cargo.toml:314-316`](../../Cargo.toml#L314-L316 "nonos-capsule-driver-igb")) and sdhci in desktop-offline ([`Cargo.toml:333`](../../Cargo.toml#L333 "nonos-capsule-driver-sdhci")).
3. **Intel Wi-Fi.** AX200, AX201 and 9560, in most Intel laptops from 2018 to 2022, were
   recognised and never claimed. On main the driver carries images for the AX200 and the
   AX201 and still not for the 9560, whose JF radio image is not carried
   ([`generation.rs:45-46`](../../userland/capsule_driver_iwlwifi/src/firmware/generation.rs#L45-L46 "Qu")).
4. **Intel VMD.** The default storage mode on 11th-gen and later laptops; enumerated by the
   kernel ([`vmd/ensure.rs:30`](../../src/drivers/pci/vmd/ensure.rs#L30 "ensure")) and never booted on a real machine.

Every P0 needs a real machine to close; [the real-hardware kit](real-hardware-kit.md) says
which ones and how.

## Not covered here

CPU and SMP bring-up, firmware (UEFI, Secure Boot, TPM) and aarch64 boards are in
[Architectures](../architectures/README.md). Thunderbolt and USB4
docking beyond xHCI ordering, cameras, fingerprint readers and card readers are left for the
next pass.
