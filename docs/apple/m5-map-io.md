# MacBook Air M5: the input, power and I/O rows

This page covers the rows from input to SME, each with its ADT nodes, what
runs today and what is missing.

**A-IN.** Nodes: `mtp@84600000` ([`adt.tsv:145`](../hardware/apple-m5-j813-adt.tsv#L145 "mtp")), `dockchannel-mtp@84B00000`
(`dockchannel,t8002`, six windows of 0x1000, [`:138`](../hardware/apple-m5-j813-adt.tsv#L138 "dockchannel")),
`dart-mtp@84800000` (four windows, the first 0xc000 long, [`:147`](../hardware/apple-m5-j813-adt.tsv#L147 "dart")),
`mtp-aop-mux` ([`:148`](../hardware/apple-m5-j813-adt.tsv#L148 "mtp")). Interfaces under `mtp-transport` include
`multi-touch` ([`:140`](../hardware/apple-m5-j813-adt.tsv#L140 "multi")). Today: the FIFOs of DockChannel, the HID
transport, its start, the MTP bring-up over RTKit and the relay to the HID
capsule, tested and fuzzed on the host ([input.md](input.md),
[`mtp/driver.rs:77`](../../src/arch/aarch64/apple/mtp/driver.rs#L77 "start")). Missing: MTP started through RTKit on the M5, the
DockChannel interrupts, and the keyboard and trackpad reports read on it.

**A-PWR.** macOS: `AppleSMC` with `AppleSMCChargerUtil` and
`AppleSMCSensorDispatcher`; four `AppleSPMIController`s carry eight SPMI
devices (the two PMUs, three port controllers, `btm`, `spmi-wifibt`,
`stockholm-spmi`); 109 DART mappers on the 29 DARTs (A-DART). Nodes: `pmgr@70700000`, `smc@7C600000`, `smc-gpio@7C820000`,
`smctempsensor0`, `wdt@782B0000` (`wdt,t8142`), `nub-spmi0@78714000`.
Today: stage 1 reads the windows of the power manager; the watchdog driver
([`wdt.rs:58`](../../src/arch/aarch64/apple/wdt.rs#L58 "arm"), Asahi the Linux `apple_wdt.c` at 201be96: arm, feed, disarm
and restart on its second timer at 24 MHz, [`CLOCK_HZ`](../../src/arch/aarch64/apple/wdt.rs#L33 "CLOCK_HZ")) is tested on the host;
the stage hands its window to the kernel as `apple,wdt`
([`kernel_tree_wdt.rs:81`](../../nonos-apple-stage1/src/kernel_tree_wdt.rs#L81 "apple")), and a reboot goes through it (an Apple machine has
no PSCI), falling back to the PSCI reset, which says why and parks, if the
machine is still up 150 ms later ([`wdt_window.rs:78`](../../src/arch/aarch64/apple/wdt_window.rs#L78 "restart"),
[`src/arch/power/enter.rs:34`](../../src/arch/power/enter.rs#L34 "restart")). Missing: a
reboot on the machine. The protocol of the SMC ([`smc.rs:17`](../../src/arch/aarch64/apple/smc.rs#L17 "SMC"), Asahi the Linux
`macsmc.c` at 201be96: endpoint 0x20, its shared buffer checked to lie
wholly in the SRAM of the SMC, one command out at a time, an answer taken only
with the id of that command, notifications told apart) is tested and fuzzed on
the host; Linux takes any answer as those of the outstanding command, here one of
another id or with nothing out is set aside ([`smc.rs:25`](../../src/arch/aarch64/apple/smc.rs#L25 "command")). Power off and
restart write MBSE ([`smc_power.rs:20`](../../src/arch/aarch64/apple/smc_power.rs#L20 "MBSE"): offw then off1, rest then phra). The
stage hands the SMC ASC window to the kernel as `apple,smc`
([`kernel_tree_smc.rs:63`](../../nonos-apple-stage1/src/kernel_tree_smc.rs#L63 "apple")), and the kernel maps its mailbox
([`boot_devices.rs:59`](../../src/arch/aarch64/mmu/boot_devices.rs#L59 "MAILBOX")). The SRAM of the SMC is in none of the three windows of
the node on the M5 (0x88000, 0x4000, 0x100, [`adt.tsv:128`](../hardware/apple-m5-j813-adt.tsv#L128 "smc")): a first boot
built with `nonos-apple-smc-probe` wakes the SMC ([`smc_probe.rs:45`](../../src/arch/aarch64/apple/smc_probe.rs#L45 "probe")) and
prints the RTKit buffers the SMC named; every boot says the address of the
shared buffer ([`smc_first_read.rs:57`](../../src/arch/aarch64/apple/smc_first_read.rs#L57 "buffer")), which places it. The keys of the battery, charger, lid, power
button and temperatures are a closed list that is only read ([`smc_keys.rs:34`](../../src/arch/aarch64/apple/smc_keys.rs#L34 "Key")). Each comes in the
answer itself, so they need no shared buffer, which the kernel only reads ([smc.md](smc.md), [`smc.rs:53`](../../src/arch/aarch64/apple/smc.rs#L53 "without_buffer")). The one session the
kernel holds polls them ([`smc_service.rs:59`](../../src/arch/aarch64/apple/smc_service.rs#L59 "step")), stepped from the loop of init and never waited for;
an SMC that asks for RAM is refused, since no DART is before it ([`smc_own_memory.rs:55`](../../src/arch/aarch64/apple/smc_own_memory.rs#L55 "Buffers")). The
charge, the charger, whether the battery is charged and the minutes left ([`smc_battery.rs:44`](../../src/arch/aarch64/apple/smc_battery.rs#L44 "report_word"))
answer `MkBatteryStatus`, and the lid and power button post their keys to the shell
([`smc_report.rs:54`](../../src/arch/aarch64/apple/smc_report.rs#L54 "lid_button")). The hottest temperature is kept with no mark on it ([`smc_heat.rs:75`](../../src/arch/aarch64/apple/smc_heat.rs#L75 "thermal_word")), and
the first reading says which keys gave no value ([`smc_first_read.rs:91`](../../src/arch/aarch64/apple/smc_first_read.rs#L91 "silent")). It says,
in one line, the charge, the charger and the lid ([`smc_battery_line.rs:28`](../../src/arch/aarch64/apple/smc_battery_line.rs#L28 "battery_line")). Missing: that boot
answer, power off wired to it, the shutdown flag of the PMU, a temperature at which to act, power
domains, and sleep.

**A-USB.** Two USB-C ports, `port-usb-c-1` and `port-usb-c-2`
(`dock,usb-c`, [`adt.tsv:283`](../hardware/apple-m5-j813-adt.tsv#L283 "port")), each a chain of the nodes below; port 0 are listed, port
1 are the same at +0x8000000 (`usb-drd1@A280000`, `atc-phy1@AA90000`,
`dart-usb1@AF00000`, `acio1@9F00000`, `atc1-*`). How they start: [usb-ports.md](usb-ports.md).

| Node | Compatible | Windows (as the ADT gives them) | Interrupts | Role |
|---|---|---|---|---|
| `usb-drd0@2280000` ([`:159`](../hardware/apple-m5-j813-adt.tsv#L159 "usb")) | `usb-drd,t8142` | 0x402280000+0x11800, 0x402200000+0x4000, 0x40228c000+0x5800, 0x402a84000+0x4000, 0x402800000+0x4000, 0x402a80000+0x4000 (the dump cuts the rest) | 1511-1514, 1489 | DWC3 dual-role controller: xHCI host registers in the first window; `usb-drd0-port-hs` and `-port-ss` children |
| `atc-phy0@2A90000` ([`:157`](../hardware/apple-m5-j813-adt.tsv#L157 "atc")) | `atc-phy,t8142`, `atc-phy,t8132` | 0x402a90000+0x4000, 0x402800000+0x4000, 0x403000000+0x58000, 0x400000000+0x1000000 | none | the Type-C PHY: USB2, USB3 lanes, DisplayPort and USB4 muxing, lane orientation |
| `dart-usb0@2F00000` ([`:158`](../hardware/apple-m5-j813-adt.tsv#L158 "dart")) | `dart,t8110` | 0x402f00000+0xc000, 0x402f80000+0xc000 | 1515 | the controller IOMMU; all its DMA goes through it |
| `hpm0@C`, `hpm1@A`, `hpm5@8` on `nub-spmi-a0@78908000` ([`:173`](../hardware/apple-m5-j813-adt.tsv#L173 "hpm0")) | `usbc,sn201202x,spmi` | SPMI addresses 0xC, 0xA, 0x8 | 11/17/19, 37/43/45, 63/69/71 | the Type-C port controllers (plug, orientation, power delivery), on SPMI where earlier Macs had I2C |
| `atcrt0@18`, `atcrt1@19` on `i2c2@95018000` ([`:155`](../hardware/apple-m5-j813-adt.tsv#L155 "atcrt0")) | `atcrt` | I2C 0x18, 0x19 | none | the ports' retimers |
| `acio0@1F00000` ([`:66`](../hardware/apple-m5-j813-adt.tsv#L66 "acio0")), `acio-cpu0@1108000`, `dart-acio0@1A80000` | `acio,v2`, `iop,mxwrap-acio`, `dart,t8110` | 0x401f00000+0x100000 and five 16 KiB windows; DART 0x401a80000+0xc000 | 1519-1542, 1546 | USB4 and Thunderbolt: the router, its RTKit coprocessor and its DART |
| `atc0-dpxbar`, `atc0-dpphy`, `atc0-dpin0`, `atc0-dpin1` | `atc-dp*,t8142` | 0x40304c000, 0x401e50000, 0x401e58000 | 1543, 1544 | DisplayPort alt mode over the port |

macOS drives each controller as `AppleT8142USBXHCI`
(`AppleSynopsysUSB40XHCI`), at locations 0x00000000 and 0x01000000, with
`AppleT8132TypeCPhy` on the PHY, `AppleT8110DART` with an `IODARTMapper`
on the DART, `AppleHPMARMSPMI` on each port controller and
`AppleTypeCRetimer` on the retimers. The reference USB Ethernet adapter,
an ASIX AX88179B (0b95:1790, 5 Gb/s), sits on `usb-drd0-port-ss`, and
macOS binds it with its generic CDC-NCM driver, control interface 0 and
data interface 1 (`AppleUSBNCMControl`, `AppleUSBNCMData`, `en5`): NCM
with configuration selection drives it, and the vendor mode of ASIX is the
fallback.

Today: the kernel has xHCI and the USB class drivers of [the device classes](m5-map.md#device-classes-for-production-ready) for PC
hardware; the first stage finds both ports in the tree ([`adt_usb.rs:30`](../../nonos-apple-stage1/src/adt_usb.rs#L30 "pub fn find")), and nothing
starts them. Missing, in order: the SPMI host and the SN201202x port controller
(attach, orientation, role); the ATC PHY USB2 and USB3 bring-up for the attached
orientation; the DWC3 put in host mode, after which the existing xHCI driver
runs on its first window with every buffer mapped through `dart-usb0` (A-DART
first); then the class drivers
unchanged. USB4 (`acio`) comes after, with A-RTK.

**A-NET.** macOS drives it with `AppleCentauriControl`, `AppleCentauriAlpha`
and `AppleCentauriBeta` (DriverKit, `IOUserNetworkWLAN` for Wi-Fi); the card
reports chip id 0x11 and firmware 72.129.725 N1B1 to macOS, and no N1
firmware is in `/usr/share/firmware/wifi`, which holds only Broadcom
folders, so it is elsewhere or held on the chip. `centauri` and `bluetooth` behind `apcie@B0000000`
([`adt.tsv:47`](../hardware/apple-m5-j813-adt.tsv#L47 "apcie")), PCIe IDs
106b:1901, 106b:1902 and 106b:1903: The Apple own N1 chip, not the Broadcom
parts earlier Macs used. No public driver or documentation exists for it,
in Linux or elsewhere, so this is the hardest row. Today: nothing. The facts
known and missing are in [pcie.md](pcie.md) for the host and [n1.md](n1.md) for the chip. Until a driver exists, the nearest route to a network is USB Ethernet.

**A-DCP.** macOS: `AppleMobileDispH17G-DCP` (`IOMobileFramebufferShim`,
`AppleDCPLinkServiceSoC`). Nodes: `dcp@76E00000` ([`adt.tsv:178`](../hardware/apple-m5-j813-adt.tsv#L178 "dcp")), `disp0@74000000`, `dart-dcp`,
`dart-disp0`, and `dcpext0`, `dcpext1` for external displays. Today:
nothing. Missing: DCP over RTKit for brightness, modes and external
screens. The panel works without it through the framebuffer (A-FB).

**A-SME.** The cores report SME2p1 with a 512-bit SVL. Tasks are offered
SME: the first SME instruction of a task opens it, and its Z, P, ZA and ZT0 are
switched with it ([`src/arch/aarch64/fpu/sme_switch.rs:90`](../../src/arch/aarch64/fpu/sme_switch.rs#L90 "first_use")), in a 6,336-byte area
([`AREA`](../../src/arch/aarch64/fpu/sme_slot.rs#L31 "AREA")), saved before the
FP/SIMD save and restored after it, and taken back when a switch picks the
same task again. The `proof-sme` boot cell holds the moves; `esp-capsules`
holds a task ZA, Z0, P0 and TPIDR2_EL0 across 200 yields each; each
task has its own TPIDR2_EL0, and a foreign exec starts with none of it
([`fresh_image`](../../src/arch/aarch64/fpu/sme_tpidr2.rs#L52 "fresh_image")). A foreign signal handler while streaming mode or ZA
is live ends its thread ([`guest.rs:34`](../../src/arch/aarch64/fpu/guest.rs#L34 "refuse_if_sme_live")). HWCAP2 names SME, SME2 and SME2p1 at spawn
([`hwcap.rs:69`](../../src/arch/aarch64/cpu/hwcap.rs#L69 "sme"), [`src/arch/aarch64/cpu/start_words.rs:34`](../../src/arch/aarch64/cpu/start_words.rs#L34 "put")). A
core without SME refuses, and says why ([`refuse_sme`](../../src/arch/aarch64/exceptions/handlers/sync.rs#L102 "refuse_sme")). Tide `sme` class
tiles sixteen rows and sixteen activations an instruction through the
streaming unit outer products ([`arm_sme.rs:19`](../../userland/tide_engine/src/kernels/arm_sme.rs#L19 "sixteen")), and on macOS the
bench declares it from sysctl ([`macos.rs:19`](../../userland/tide_bench/src/macos.rs#L19 "FEAT_SME"),
[decode on the M5](m5-decode.md)). An asynchronous redirect
(ADR 0002) holds SME state and TPIDR2_EL0 across its handler, which the
`proof-sme` cell checks byte for byte ([sme.md](sme.md)). The Tide capsule
on NØNOS is spawned with the hwcap words in its start header
([`spawn.rs:78`](../../src/userspace/capsule_tide/spawn.rs#L78 "argv")). Missing: a run on the M5.
