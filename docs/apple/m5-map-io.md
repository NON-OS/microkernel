# MacBook Air M5: the input, power and I/O rows

This page covers the rows from input to SME, each with its ADT nodes, what
runs today and what is missing.

**A-IN.** Nodes: `mtp@84600000`, `dockchannel-mtp@84B00000`
(`dockchannel,t8002`, six windows of 0x1000, `fifo-size` 0x800),
`dart-mtp@84800000` (four windows, the first 0xc000 long; `mapper-mtp`
stream 0, which both `mtp` and `mtp-transport` name as `iommu-parent`),
`mtp-aop-mux`. Interfaces under `mtp-transport` include `multi-touch`
(`C1FD1,4`). Today: the
The FIFOs of DockChannel, tested and fuzzed on the host ([input.md](input.md)).
Missing: MTP started through RTKit on the M5, the DockChannel
interrupts, and the HID transport with the keyboard and trackpad
reports.

**A-PWR.** macOS: `AppleSMC` with `AppleSMCChargerUtil` and
`AppleSMCSensorDispatcher`; four `AppleSPMIController`s carry eight SPMI
devices (the two PMUs, three port controllers, `btm`, `spmi-wifibt`,
`stockholm-spmi`); 109 DART mappers on the 29 DARTs (A-DART). Nodes: `pmgr@70700000`, `smc@7C600000`, `smc-gpio@7C820000`,
`smctempsensor0`, `wdt@782B0000` (`wdt,t8142`), `nub-spmi0@78714000`.
Today: stage 1 reads the windows of the power manager; the watchdog driver
(`src/arch/aarch64/apple/wdt.rs`, Asahi the Linux `apple_wdt.c` at 201be96:
arm, feed, disarm and restart on its second timer at 24 MHz) is tested on
the host; the stage hands its window to the kernel as `apple,wdt`, and a
reboot goes through it (an Apple machine has no PSCI), falling back to
The stranded line of PSCI if the machine is still up 150 ms later. Missing: a
reboot on the machine. The protocol of the SMC (`smc.rs`, Asahi the Linux
`macsmc.c` at 201be96: endpoint 0x20, its shared buffer checked to lie
wholly in the SRAM of the SMC, one command out at a time, an answer taken only
with the id of that command, notifications told apart) is tested and fuzzed on
the host; Linux takes any answer as those of the outstanding command, here one of
another id or with nothing out is set aside. Power off and restart write
MBSE (`smc_power.rs`: offw then off1, rest then phra). The stage hands the
SMC ASC window to the kernel as `apple,smc`, and the kernel maps its
mailbox. The SRAM of the SMC is in none of the three windows of the node on the M5
(0x88000, 0x4000, 0x100): a first boot built with `nonos-apple-smc-probe`
wakes the SMC (`smc_probe.rs`) and prints the address of the shared buffer and
the RTKit buffers the SMC named, which places it. Missing: that boot
answer, power off wired to it, the shutdown flag of the PMU, the SMC keys
(battery, thermals, lid, power button), power domains, and sleep.

**A-USB.** Two USB-C ports, `port-usb-c-1` and `port-usb-c-2`
(`dock,usb-c`), each a chain of the nodes below; port 0 are listed, port
1 are the same at +0x8000000 (`usb-drd1@A280000`, `atc-phy1@AA90000`,
`dart-usb1@AF00000`, `acio1@9F00000`, `atc1-*`).

| Node | Compatible | Windows (as the ADT gives them) | Interrupts | Role |
|---|---|---|---|---|
| `usb-drd0@2280000` | `usb-drd,t8142` | 0x402280000+0x11800, 0x402200000+0x4000, 0x40228c000+0x5800, 0x402a84000+0x4000, 0x402800000+0x4000, 0x402a80000+0x4000 (the dump cuts the rest) | 1511-1514, 1489 | DWC3 dual-role controller: xHCI host registers in the first window; `usb-drd0-port-hs` and `-port-ss` children |
| `atc-phy0@2A90000` | `atc-phy,t8142`, `atc-phy,t8132` | 0x402a90000+0x4000, 0x402800000+0x4000, 0x403000000+0x58000, 0x400000000+0x1000000 | none | the Type-C PHY: USB2, USB3 lanes, DisplayPort and USB4 muxing, lane orientation |
| `dart-usb0@2F00000` | `dart,t8110` | 0x402f00000+0xc000, 0x402f80000+0xc000 | 1515 | the controller IOMMU; all its DMA goes through it |
| `hpm0@C`, `hpm1@A`, `hpm5@8` on `nub-spmi-a0@78908000` | `usbc,sn201202x,spmi` | SPMI addresses 0xC, 0xA, 0x8 | 11/17/19, 37/43/45, 63/69/71 | the Type-C port controllers (plug, orientation, power delivery), on SPMI where earlier Macs had I2C |
| `atcrt0@18`, `atcrt1@19` on `i2c2@95018000` | `atcrt` | I2C 0x18, 0x19 | none | the ports' retimers |
| `acio0@1F00000`, `acio-cpu0@1108000`, `dart-acio0@1A80000` | `acio,v2`, `iop,mxwrap-acio`, `dart,t8110` | 0x401f00000+0x100000 and five 16 KiB windows; DART 0x401a80000+0xc000 | 1519-1542, 1546 | USB4 and Thunderbolt: the router, its RTKit coprocessor and its DART |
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
hardware; nothing on these nodes. Missing, in order: the SPMI host and the
SN201202x port controller (attach, orientation, role); the ATC PHY USB2
and USB3 bring-up for the attached orientation; the DWC3 put in host mode,
after which the existing xHCI driver runs on its first window with every
buffer mapped through `dart-usb0` (A-DART first); then the class drivers
unchanged. USB4 (`acio`) comes after, with A-RTK.

**A-NET.** macOS drives it with `AppleCentauriControl`, `AppleCentauriAlpha`
and `AppleCentauriBeta` (DriverKit, `IOUserNetworkWLAN` for Wi-Fi); the card
reports chip id 0x11 and firmware 72.129.725 N1B1 to macOS, and no N1
firmware is in `/usr/share/firmware/wifi`, which holds only Broadcom
folders, so it is elsewhere or held on the chip. `centauri` and `bluetooth` behind `apcie@B0000000`, PCIe IDs
106b:1901, 106b:1902 and 106b:1903: The Apple own N1 chip, not the Broadcom
parts earlier Macs used. No public driver or documentation exists for it,
in Linux or elsewhere, so this is the hardest row: it needs the PCIe host
(`apcie,t8142`), DART, and a driver written from the behaviour of the device. Until it exists, the M5 reaches a network over USB Ethernet.

**A-DCP.** macOS: `AppleMobileDispH17G-DCP` (`IOMobileFramebufferShim`,
`AppleDCPLinkServiceSoC`). Nodes: `dcp@76E00000`, `disp0@74000000`, `dart-dcp`,
`dart-disp0`, and `dcpext0`, `dcpext1` for external displays. Today:
nothing. Missing: DCP over RTKit for brightness, modes and external
screens. The panel works without it through the framebuffer (A-FB).

**A-SME.** The cores report SME2p1 with a 512-bit SVL. Tasks are offered
SME: the first SME instruction of a task opens it, and its Z, P, ZA and ZT0 are
switched with it (`fpu/sme*.rs`), in a 6,336-byte area, saved before the
FP/SIMD save and restored after it, and taken back when a switch picks the
same task again. The `proof-sme` boot cell holds the moves; `esp-capsules`
holds a task ZA, Z0, P0 and TPIDR2_EL0 across 200 yields each; each
task has its own TPIDR2_EL0, and a foreign exec starts with none of it. A foreign signal is
refused while streaming mode or ZA is live, and the handlers of the libc start
with both off, as AAPCS64 holds at the call that raises them. HWCAP2 names
SME, SME2 and SME2p1 at spawn (`cpu/hwcap.rs`, `cpu/start_words.rs`). A
core without SME refuses, and says why. Tide `sme` class tiles a batch
of sixteen activations or more through the streaming unit outer
products (`kernels/arm_sme*.rs`), and on macOS the bench declares it from
sysctl ([decode on the M5](m5-decode.md)). An asynchronous redirect
(ADR 0002) holds SME state and TPIDR2_EL0 across its handler, which the
`proof-sme` cell checks byte for byte. Missing: a run of that cell, a run
on the M5, and the Tide capsule on
NØNOS declaring the class from the kernel hwcaps.
