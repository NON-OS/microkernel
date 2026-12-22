# Hardware support by class, and the gaps in order (2026-10-24)

What NONOS drives on the PCs of the last ten years, measured on main,
and the order in which the gaps are closed. The
user-facing matrix is docs/hardware/MATRIX.md; this is the engineering
view, every class against mainstream chips with its blocker. Procedures for
testing on a real machine sit beside it, one per driver (procedure-*.md).

## Evidence, never rounded up

- **hw**: a hardware report from a real machine shows it. One exists: the Gemini Lake
  laptop of 6 October 2026, image commit not recorded (docs/hardware/MATRIX.md).
- **booted**: a QEMU boot in the tree reaches it. No QEMU target in the tree
  asserts a device marker today: mk/40-boot-tests.mk calls tests/boot/*.sh, which
  is absent, and tools/nonos_qemu/lane_*.py add devices and check nothing.
  So "booted" below means "runs in the default QEMU machine", never more.
- **host**: a proofs crate runs the shipping driver source against a model.
  Counts are `#[test]` items (`grep -rc --include=*.rs`), not cargo runs.
- **design**: code or docs only.
State: **none**, **partial** (what is missing), **done** (what proves it).
"In the image" means both columns yes: listed in microkernel-full-gui
(Cargo.toml) and signed (its manifest in nonos-data/trust/capsules).
Commonality is an estimate for x86 desktops and laptops sold
2015 to 2025: **very common** (most machines of a vendor or era), **common**,
**niche**. It is an estimate, not a measurement; hardware reports correct it.

## Parts

- [coverage-storage.md](coverage-storage.md): AHCI, NVMe, VMD/RST, xHCI, hubs, HID, MSC, SD
- [coverage-net.md](coverage-net.md): Intel and Realtek wired, Intel/Realtek/MediaTek Wi-Fi
- [coverage-gpu.md](coverage-gpu.md): GOP, i915-class, AMD, NVIDIA, PS/2, I2C-HID, HDA
- [coverage-platform.md](coverage-platform.md): ACPI tables, AML, battery, thermal, power, suspend, Thunderbolt, fuzzing

## What blocks the most machines

Two kinds of gap. The first needs no code, only the seal with the release
keys and, for some, a decision; it opens more machines
than any code can:

| Waiting on a seal or a decision | Machines it opens |
|---|---|
| e1000e trust files and full-gui (I217/I218/I219) | very common: most Intel laptops and desktops 2013-2025 |
| usb_hub trust files and full-gui | very common: any keyboard behind a hub, dock or monitor |
| capsule_acpi seal, and a decision on Admin or a Firmware capability for it | very common: battery, thermal, lid, AML power button, desktop power-off |
| gpio seal (touchpad interrupts instead of polling) | common: every I2C-HID touchpad |
| ehci trust files (Haswell/Broadwell ports routed to EHCI) | common in 2014-2015 machines |
| sdhci trust files (listed in full-gui, unsigned) | common: eMMC laptops, SD slots |
| intel_display seal, and the kernel record of the bootfb | very common for native modes; GOP covers display meanwhile |

The second is code, in this order (each line names
the matrix row):

1. Display fallback, done on main: a firmware with no linear GOP mode is
   named by the loader, the kernel and the compositor, which keeps waiting
   for a driver (booted with no display device, the
   other reasons host-tested); the cap of a surface follows the boot framebuffer
   from 64 MiB to 128 MiB, so 6K and 8K register (booted
   on the default QEMU machine, the raised range host-tested). Evidence in
   docs/hardware/evidence/2026-10-25/. (display-input-audio.md)
2. Wired: igc (I225/I226) into the kernel, scope row and spawn, once its
   endpoints are decided; rtl8169 per-revision PHY and ePHY setup
   from the datasheets of Realtek; e1000e NVM-driven LCD configuration.
3. Intel Wi-Fi: the 22000-family transport (AX200, AX201, 9560 on CNVi),
   the bulk of Intel laptops 2018-2022; only SO-platform AX211 boots today.
4. Power-off: the leave phase is on main (host-tested, not
   booted): NVMe CC.SHN, AHCI flush and standby, flushes for the rest,
   within 15 s (6 s when critical), once per boot. Reached today by the
   reboot and admin shutdown paths; the desktop power-off waits on
   capsule_acpi, and running the leave before \_PTS(5) is a separate task.
5. xHCI: XUSB2PR/USB3_PSSEN switch-over done (host-tested); quirks as reports show.
6. HDA: Conexant, Cirrus and IDT codec setup, CORB/RIRB recovery and the
   codec-walk sweep done (host-tested); per-board pin fixups as boards report.
7. ACPI robustness: DMAR, IVRS and `_DSM` sweeps done (host-tested).
8. rtsx: 5249, 525A, 5260, 5261 bring-up; PS/2 touchpad protocols last.

Each of these is written from datasheets and published specifications
(code derived from Linux is kept out of what ships), and lands with a proof
and a mutant per rule and a procedure-*.md here. The infrastructure comes
first: a QEMU run that asserts a boot marker per device, so that "booted"
means something; the default QEMU devices e1000e, igb, nvme, ahci, xhci,
ehci and intel-hda are what it covers.

Every booted hardware run, by date, with its screenshots: [hardware evidence](evidence/README.md).
