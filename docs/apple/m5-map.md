# MacBook Air M5: device map

This page maps each Apple-silicon row of [the roadmap](../roadmap/apple.md)
to the nodes of the Apple device tree of the reference machine (ADT), and says
what NØNOS does with them today and what is missing. The tree is
[`docs/hardware/apple-m5-j813-adt.tsv`](../hardware/apple-m5-j813-adt.tsv):
288 nodes, read on the machine with `ioreg -lw0 -p IODeviceTree`. What
macOS binds to them is [`apple-m5-j813-ioservice.tsv`](../hardware/apple-m5-j813-ioservice.tsv)
(1,716 services: depth, node, class, driver bundle, compatible), with
`apple-m5-j813-sysctl.txt` and `apple-m5-j813-firmware-names.txt` beside it. Addresses
below are as the ADT gives them, in the child address space of arm-io. Stage 1
translates them through arm-io `ranges`, which the dump does not include.

## The machine

| | |
|---|---|
| Model | MacBook Air, Mac17,3, board J813, board-id 0x24 |
| SoC | t8142 (M5), arm-io compatible `arm-io,t8142` |
| Firmware | system firmware and OS loader 18000.161.9; macOS 26.6 (25G72) |
| Memory | 24 GB (hw.memsize 25769803776), 16 KiB pages, 128-byte cache lines |
| Timer | 24 MHz timebase |
| CPUs | cpu0-5 `apple,sawtooth` efficiency cores, MPIDR aff1 0, 6 MiB L2; cpu6-9 `apple,everest` performance cores, MPIDR 0x100-0x103, 16 MiB L2 |
| ISA | SME, SME2, SME2p1 (SVL 512 bits), BF16, I8MM, PAuth2 with FPAC, BTI, MTE2 and MTE4, LSE2, ECV, WFxT; no SSBS, no SPECRES |
| Storage | APPLE SSD AP1024Z, 1 TB |
| Panel | 2560x1664, Parade DP855 timing controller on `spi4@95110000` |
| Wireless | Apple N1 (`centauri`), PCIe 106b:1901/1902/1903 behind `apcie@B0000000` |

## Rows

The program these rows serve, in order and with the evidence each needs,
is in [the Apple roadmap](../roadmap/apple.md): A-CPU and A-SME are its
row 1, A-AIC row 2, A-RTK row 3, A-NVMe row 4, A-FB and A-DCP row 5, A-IN
row 6, A-PWR row 7, A-USB row 8 and A-NET row 9; A-DART is under every
row that does DMA.

**A-CPU.** Ten cores: four performance (macOS: "Super") and six
efficiency; 24 GiB; cache line 128 bytes; SME, SME2 and SME2p1, with a
streaming vector of at most 64 bytes (row A-11). Nodes: `cpus/cpu0@0` to `cpu9@103`; `pmgr@70700000`
(`pmgr1,t8142`). Today: stage 1 reads every core from `cpus`, starts the
waiting ones through `cpu-impl-reg` and parks them for the kernel, and
writes them into the FDT of the kernel by MPIDR; the kernel brings up every core
it is given. The stage boots whichever core iBoot entered on, which need
not be cpu0. Missing: a run on the machine; cluster frequency and idle
states, which go through the power manager and `pmp@70E00000`.

**A-AIC.** Nodes: `aic@71000000` (`aic,3`, 0x1cc000 long),
`aic-timebase@81180000`. Today: stage 1 accepts `aic,3` and hands the
kernel its window; `src/arch/aarch64/apple` drives AIC3 (`apple_aic`), with
the register layout and FIQ sources tested in `userland/apple_proofs`.
Missing: a run on the machine.

**A-DART.** 29 nodes `dart,t8110`, one per DMA master, among them
`dart-apcie0@78000000`, `dart-usb0@2F00000`, `dart-usb1@AF00000`,
`dart-mtp@84800000`, `dart-dcp@76340000`, `dart-disp0@76300000`,
`dart-aop@80FC0000`, `dart-sio@95060000`. Today: the t8110 driver
geometry, 16 KiB page tables, reset, attach, TLB flush, retire and fault
read, tested and fuzzed on the host ([dart.md](dart.md)); the DARTs and
their mappers read from the ADT into the tree of the kernel, a device
`iommus` resolved from its `iommu-parent`; the DARTs behind
`memory::iommu` when no SMMU is in service. Missing: a run on the M5, and
grants placed on 16 KiB pages by the broker. No DMA device is turned on before it, since DMA goes
through an IOMMU or not at all.

**A-RTK.** The coprocessors are `iop,ascwrap-v6` nodes: `ans@71600000`,
`smc@7C600000`, `mtp@84600000`, `dcp@76E00000`, `aop@80600000`,
`pmp@70E00000`, `sio@95E00000`. Today: the ASC mailbox and RTKit
messages and boot handshake, a session that runs one coprocessor, and the
memory its RTKit asks for given through its IOMMU, tested and fuzzed on
the host ([coprocessors.md](coprocessors.md)). Missing: a coprocessor
started on the M5; this is shared by every row below that names a
coprocessor.

**A-NVMe.** Nodes: `ans@71600000`, `sart-ans@75C50000`
(`sart,coastguard`). Today: nothing on Apple; the NVMe driver capsule
serves PCIe controllers. Missing: ANS brought up through RTKit, the SART
that bounds the DMA of ANS (the `coastguard` variant is new to M5 and
undocumented), and NVMe queues over the MMIO of ANS.
macOS: `AppleANS3CGv2Controller` (IONVMeFamily) over `RTBuddy(ANS2)`, the
APPLE SSD AP1024Z, with the data of the user on namespace `NS_01`
(`IOEmbeddedNVMeBlockDevice`) and the namespaces of the Secure Enclave
(`NS_02`, `NS_03`) beside it; an `NVMeSEPNotifier` is present. NONOS reads
and writes `NS_01` alone and never issues a command to another namespace.

**A-FB.** iBoot leaves the panel lit and passes the
framebuffer in its boot arguments. The ADT map gives the panel as
2560x1664 and the display service of macOS as 2048x1332; which one iBoot
framebuffer is, the stage `panel` line on the A1 photograph says.
Today: stage 1 draws its console on it
(`fbcon.rs`) and hands it to the kernel in the loader handoff, Reserved in
the memory map of the handoff: BGRX at depth 32, XRGB2101010 at depth 30
(`handoff_fb.rs`), which the kernel console packs and draws
(`kernel_core/init/framebuffer/packing.rs`). Missing: a run on the M5.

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
(`src/arch/aarch64/apple/wdt.rs`, Asahi Linux `apple_wdt.c` at 201be96:
arm, feed, disarm and restart on its second timer at 24 MHz) is tested on
the host; the stage hands its window to the kernel as `apple,wdt`, and a
reboot goes through it (an Apple machine has no PSCI), falling back to
The stranded line of PSCI if the machine is still up 150 ms later. Missing: a
reboot on the machine. The protocol of the SMC (`smc.rs`, Asahi Linux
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
| `dart-usb0@2F00000` | `dart,t8110` | 0x402f00000+0xc000, 0x402f80000+0xc000 | 1515 | the IOMMU of the controller; all its DMA goes through it |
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

Today: the kernel has xHCI and the USB class drivers below for PC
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
106b:1901, 106b:1902 and 106b:1903: The N1 chip of Apple, not the Broadcom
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
NØNOS declaring the class from the hwcaps of the kernel.

## Device classes, for production ready

Every class below works the same on x86_64 (xHCI under VT-d) and on the
M5 (the xHCI of DWC3 under DART), from one driver each, with a fuzzed parser
for every descriptor and frame it reads, DMA only through the IOMMU, and
its rated speed measured against Linux on the same device:

- USB networking: CDC-NCM and CDC-ECM (`capsule_driver_cdc_ncm`,
  `capsule_driver_cdc_ecm`); ASIX AX88179, AX88178A, AX88179A and AX88179B
  in vendor mode (`capsule_driver_ax88179`); Realtek RTL8152, RTL8153,
  RTL8156 and RTL8157 (`capsule_driver_rtl8153`, which today knows the
  RTL8153 alone).
- USB storage: Bulk-Only Transport and UAS (`capsule_driver_usb_msc`,
  `nonos_uas`).
- USB HID: keyboards and mice, boot and report protocol
  (`capsule_driver_usb_hid`).
- USB hubs, USB 2 and USB 3 (`capsule_driver_usb_hub`).
- USB audio and microphones (`capsule_driver_usb_audio`,
  `capsule_driver_usb_mic`), after the rest.
- Thunderbolt and USB4 docks: on the M5 through `acio`; their USB, PCIe
  and DisplayPort tunnels reach the drivers above.

## Not driven

`sgx@70000000` (`gpu,t8142`), `ane@10000000`, `isp@90000000`, `avd`,
`ave`, the audio controllers, and `sep@FA600000`: no public interface
exists for the GPU and Neural Engine on M5, and the Secure Enclave is
closed by design.

## First boot

Row A1, the first stage on the panel, is run by the procedure in
[a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md).
