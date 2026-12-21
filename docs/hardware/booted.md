# Hardware support by class, and the gaps in order (2026-10-24)

What NONOS drives on the PCs of the last ten years, measured on main,
and the order in which the gaps are closed. The
user-facing matrix is docs/hardware/MATRIX.md; this is the engineering
view, every class against mainstream chips with its blocker. Procedures for
testing on a real machine sit beside it, one per driver (procedure-*.md).

## Evidence, never rounded up

- **hw**: a hardware report from a real machine shows it. One exists: the Gemini Lake
  laptop of 6 October 2026, image commit not recorded (docs/hardware/MATRIX.md).
- **booted**: a QEMU boot in the tree reaches it. The make targets in
  mk/40-boot-tests.mk still call tests/boot/*.sh, which is absent
  ([`mk/40-boot-tests.mk:7`](../../mk/40-boot-tests.mk#L7 "ramfs_round_trip")), and the
  lanes of tools/nonos_qemu only add devices
  ([`lane_devices.py:23`](../../tools/nonos_qemu/lane_devices.py#L23 "PLAIN")).
  The one run that checks device lines is tools/hwmatrix: a row fails when a
  line it expects is missing from the log
  ([`judge.py:80`](../../tools/hwmatrix/judge.py#L80 "expect")); its results
  are the [emulated matrix](emulated-matrix.md). Elsewhere "booted" below
  means "runs in the default QEMU machine", never more.
- **host**: a proofs crate runs the shipping driver source against a model.
  Counts are `#[test]` items (`grep -rc --include=*.rs`), not cargo runs.
- **design**: code or docs only.
State: **none**, **partial** (what is missing), **done** (what proves it).
"In the image" means both columns yes: listed in microkernel-full-gui
([`Cargo.toml:1274`](../../Cargo.toml#L1274 "microkernel-full-gui")) and signed
(its manifest in nonos-data/trust/capsules).
Commonality is an estimate for x86 desktops and laptops sold
2015 to 2025: **very common** (most machines of a vendor or era), **common**,
**niche**. It is an estimate, not a measurement; hardware reports correct it.

## Parts

- [coverage-storage.md](coverage-storage.md): AHCI, NVMe, VMD/RST, xHCI, hubs, HID, MSC, SD
- [coverage-net.md](coverage-net.md): Intel and Realtek wired, Intel/Realtek/MediaTek Wi-Fi
- [coverage-gpu.md](coverage-gpu.md): GOP, i915-class, AMD, NVIDIA, PS/2, I2C-HID, HDA
- [coverage-platform.md](coverage-platform.md): ACPI tables, AML, battery, thermal, power, suspend, Thunderbolt, fuzzing

## What blocks the most machines

Two kinds of gap. The first needs no code, only a seal with the release
keys or a decision on which image carries a driver. On main most of the
seals this page waited for are done; each row is read from the tree:

| Driver | State on main | Machines it opens |
|---|---|---|
| e1000e (I217/I218/I219) | sealed, in full-gui ([`Cargo.toml:1283`](../../Cargo.toml#L1283 "nonos-capsule-driver-e1000e")) | very common: most Intel laptops and desktops 2013-2025 |
| usb_hub | sealed, in full-gui ([`Cargo.toml:1296`](../../Cargo.toml#L1296 "nonos-capsule-driver-usb-hub")) | very common: any keyboard behind a hub, dock or monitor |
| capsule_acpi | sealed, in full-gui, built power-only ([`Cargo.toml:1278-1281`](../../Cargo.toml#L1278-L1281 "AML")) | very common: battery, lid, AML power button |
| ehci (Haswell/Broadwell ports routed to EHCI) | sealed, in full-gui ([`Cargo.toml:1295`](../../Cargo.toml#L1295 "nonos-capsule-driver-ehci")) | common in 2014-2015 machines |
| sdhci | sealed, in desktop-offline, which full-gui builds on ([`Cargo.toml:1184`](../../Cargo.toml#L1184 "nonos-capsule-driver-sdhci")) | common: eMMC laptops, SD slots |
| gpio (touchpad interrupts instead of polling) | no trust files, in no image profile ([`Cargo.toml:313`](../../Cargo.toml#L313 "nonos-capsule-driver-gpio")) | common: every I2C-HID touchpad |
| intel_display | sealed, held out of the image ([`display_profiles.txt:1`](../../scripts/baselines/display_profiles.txt#L1 "nonos-capsule-driver-intel-display")) | very common for native modes; GOP covers display meanwhile |

The second is code, in this order (each line names
the matrix row):

1. Display fallback, done on main: a firmware with no linear GOP mode is
   named by the loader, the kernel and the compositor, which keeps waiting
   for a driver
   ([`report.rs:38`](../../nonos-bootloader/src/display/gop/report.rs#L38 "log_error");
   booted with no display device, the
   other reasons host-tested); the cap of a surface follows the boot framebuffer
   from 64 MiB to 128 MiB
   ([`cap.rs:28`](../../src/syscall/dispatch/router/surface_handlers/cap.rs#L28 "CEILING")),
   so 6K and 8K register (booted
   on the default QEMU machine, the raised range host-tested). Evidence in
   docs/hardware/evidence/2026-10-25/. (display-input-audio.md)
2. Wired: igc (I225/I226) into the kernel, scope row and spawn, once its
   endpoints are decided; rtl8169 per-revision PHY and ePHY setup
   from the datasheets of Realtek; e1000e NVM-driven LCD configuration.
3. Intel Wi-Fi: the 22000-family transport (AX200, AX201, 9560 on CNVi),
   the bulk of Intel laptops 2018-2022; only SO-platform AX211 boots today.
4. Power-off: the leave phase is on main (host-tested, not
   booted): NVMe CC.SHN, AHCI flush and standby, flushes for the rest,
   within 15 s (6 s when critical), once per boot
   ([`rule.rs:28-32`](../../src/hardware/block_device/leave/rule.rs#L28-L32 "TOTAL_MS")).
   Reached today by the
   reboot and admin shutdown paths; the desktop power-off waits on
   capsule_acpi, and running the leave before \_PTS(5) is a separate task.
5. xHCI: XUSB2PR/USB3_PSSEN switch-over done (host-tested,
   [`xhci_route.rs:35`](../../src/hardware/broker/pci/quirk_bits/xhci_route.rs#L35 "XUSB2PR"));
   quirks as reports show.
6. HDA: Conexant, Cirrus and IDT codec setup, CORB/RIRB recovery and the
   codec-walk sweep done (host-tested,
   [`cirrus.rs:39`](../../userland/capsule_driver_hda/src/controller/codec/cirrus.rs#L39 "verbs"),
   [`ring_steps.rs:28`](../../userland/capsule_driver_hda/src/controller/ring_steps.rs#L28 "recover"));
   per-board pin fixups as boards report.
7. ACPI robustness: DMAR, IVRS and `_DSM` sweeps done (host-tested,
   [`dmar_walk_tests.rs:26`](../../userland/kernel_proofs/src/dmar_scope/dmar_walk_tests.rs#L26 "hostile_dmars_are_walked_whole_or_cut_and_nothing_reads_past_them")).
8. rtsx: 5249, 525A, 5260, 5261 bring-up (the ids are already in its table,
   [`id.rs:26`](../../userland/capsule_driver_rtsx/src/chip/id.rs#L26 "0x5249"));
   PS/2 touchpad protocols last.

Each of these is written from datasheets and published specifications
(code derived from Linux is kept out of what ships), and lands with a proof
and a mutant per rule and a procedure-*.md here.

Every booted hardware run, by date, with its screenshots: [hardware evidence](evidence/README.md).
