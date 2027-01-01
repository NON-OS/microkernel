# MacBook Air M5: what NØNOS supports

Each part of the M5, what the tree holds for it, and what it still needs.
"Held" means tested, and fuzzed where it parses, off the target or under
QEMU. No run on the M5 is filed yet: the first is row A1
([a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md)). The device-tree
detail and the evidence behind each line are in [the M5 map](m5-map.md),
row by row.

| Part | Row | In the tree | Still needed |
|---|---|---|---|
| First stage | A1 | Reads the boot arguments, the ADT and the machine; starts and parks every core; checks the carried kernel two signatures, self-attestation and rollback floor; writes the kernel device tree and handoff. Held under QEMU at three load addresses, and refused at a load address off 16 KiB ([`check_apple_stage1.py:31`](../../scripts/check_apple_stage1.py#L31 "load")) | The A1 run on the panel |
| Kernel entry | A-2 | The stage enters the real kernel, which takes its tree and handoff, moves to TTBR1 and brings up the AIC3, its console on the panel the stage left ([`mk/20-build.mk:2071`](../../mk/20-build.mk#L2071 "nonos-mk-apple-kernel-check"), [`check_apple_kernel.py:14`](../../scripts/check_apple_kernel.py#L14 "TTBR1")); the M5 stage admits and places it | The kernel past its first Apple IPI register on the M5 |
| CPU cores | A-CPU | Every core started from the ADT and brought up by the kernel ([`start.rs:21`](../../nonos-apple-stage1/src/start.rs#L21 "cpu")) | Cluster frequency and idle states through the power manager |
| Interrupts | A-AIC | AIC3 driver: lines, FIQ sources, fast IPIs ([`aic.rs`](../../src/arch/aarch64/apple/aic.rs#L17 "AIC"), [`fast_ipi.rs:34`](../../src/arch/aarch64/apple/fast_ipi.rs#L34 "fast_ipi")); layout and sources held | A run on the M5 |
| IOMMU | A-DART | t8110 DART: geometry, 16 KiB page tables, reset, attach, flush, faults ([`unit.rs:40`](../../src/arch/aarch64/iommu/dart/unit.rs#L40 "reset")); held and fuzzed | A run on the M5 |
| Coprocessors | A-RTK | ASC mailbox, RTKit messages and boot handshake, one coprocessor run end to end, its memory through its DART ([`rtkit_session.rs:31`](../../src/arch/aarch64/apple/rtkit_session.rs#L31 "Session")); held and fuzzed | A coprocessor started on the M5 |
| Display | A-FB | iBoot framebuffer handed to the kernel at depth 32 (BGRX) or 30 (XRGB2101010) ([`handoff_fb.rs:29`](../../nonos-apple-stage1/src/handoff_fb.rs#L29 "depth")), drawn by the console of the kernel | A run on the M5. Brightness, modes and external screens need DCP (A-DCP) |
| Keyboard and trackpad | A-IN | DockChannel FIFOs and the HID transport over MTP ([`dchid_pump.rs:42`](../../src/arch/aarch64/apple/dchid_pump.rs#L42 "Pump")); held and fuzzed | MTP started through RTKit on the M5, the interrupts of the DockChannel, the reports |
| Power | A-PWR | Watchdog driver (arm, feed, disarm, restart, [`wdt.rs:58`](../../src/arch/aarch64/apple/wdt.rs#L58 "arm")); reboot through it; the SMC protocol, its probe, power-off sequence ([`smc_power.rs:68`](../../src/arch/aarch64/apple/smc_power.rs#L68 "next")), and the kernel session that only reads its keys, charge, charger, lid, button and five temperatures, one that gives no value being unknown ([`smc_keys.rs:34`](../../src/arch/aarch64/apple/smc_keys.rs#L34 "Key")); held and fuzzed | Which of the keys the SMC of the M5 holds, all taken from Linux for older machines; the answer of the SMC probe, power off wired to it; a temperature at which to act, which no source gives, so heat shuts nothing down; power domains, sleep |
| Clock | A-PWR | The stage reads the time of day from the power chip over SPMI, reads only, and hands it to the kernel; held by a model ([`wall_clock.rs`](../../nonos-apple-stage1/src/wall_clock.rs), [`spmi_read.rs`](../../nonos-apple-stage1/src/spmi_read.rs)) | A run on the M5 |
| SME | A-SME | Offered to tasks, saved per task with TPIDR2_EL0, kept across switches, power-down and an asynchronous redirect (ADR 0002), named in HWCAP2 with its sub-features ([`hwcap.rs:69`](../../src/arch/aarch64/cpu/hwcap.rs#L69 "sme")); Tide declares its SME class from those words ([sme.md](sme.md)) | The M5 run of the ZT0 moves of SME2 and of `tide-sme-check` |
| Storage | A-NVMe | A driver core for the ANS controller and its SART that can only read, held by a model and called by nothing ([ans.md](ans.md)); it refuses the M5 by name and has not run on one | The layout of the M5 `coastguard` SART and the registers of its ANS, both undocumented; the windows of ANS; a first read on the M5 |
| USB-C | A-USB | xHCI and the USB class drivers, for PC hardware; nothing on the M5 port nodes, whose start is written down ([usb-ports.md](usb-ports.md)) | In order: the SPMI controller and the SN201202x port controller, the ATC PHY USB2 and USB3 bring-up, the DWC3 in host mode, after which the existing xHCI driver runs on it |
| Wi-Fi and Bluetooth | A-NET | Nothing, for the PCIe host ([pcie.md](pcie.md)) or for the N1 chip behind it ([n1.md](n1.md)) | The registers and the start of `apcie,t8142`, and every register of the N1, none of them documented. Until then, USB Ethernet, which needs the USB-C row |
| Display coprocessor | A-DCP | Nothing | DCP over RTKit |

## Installing

[install.md](install.md) is the route from macOS to the first stage on the
panel and back, with macOS left as it was.
