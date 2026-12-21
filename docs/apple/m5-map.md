# MacBook Air M5: device map

This page maps each Apple-silicon row of [the roadmap](../roadmap/apple.md)
to the nodes of the reference machine Apple device tree (ADT), and says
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
| Model | MacBook Air, Mac17,3, board J813, board-id 0x24 ([`adt.tsv:2`](../hardware/apple-m5-j813-adt.tsv#L2 "J813AP")) |
| SoC | t8142 (M5), arm-io compatible `arm-io,t8142` ([`adt.tsv:18`](../hardware/apple-m5-j813-adt.tsv#L18 "arm")) |
| Firmware | system firmware and OS loader 18000.161.9; macOS 26.6 (25G72) |
| Memory | 24 GB (hw.memsize 25769803776), 16 KiB pages, 128-byte cache lines ([`sysctl.txt:3`](../hardware/apple-m5-j813-sysctl.txt#L3 "memsize"), [`:121`](../hardware/apple-m5-j813-sysctl.txt#L121 "pagesize"), [`:123`](../hardware/apple-m5-j813-sysctl.txt#L123 "cachelinesize")) |
| Timer | 24 MHz timebase ([`sysctl.txt:127`](../hardware/apple-m5-j813-sysctl.txt#L127 "tbfrequency")) |
| CPUs | cpu0-5 `apple,sawtooth` efficiency cores, MPIDR aff1 0, 6 MiB L2; cpu6-9 `apple,everest` performance cores, MPIDR 0x100-0x103, 16 MiB L2 ([`adt.tsv:4`](../hardware/apple-m5-j813-adt.tsv#L4 "sawtooth"), [`:13`](../hardware/apple-m5-j813-adt.tsv#L13 "everest"), [`sysctl.txt:11`](../hardware/apple-m5-j813-sysctl.txt#L11 "l2cachesize")) |
| ISA | SME, SME2, SME2p1 (SVL 512 bits), BF16, I8MM, PAuth2 with FPAC, BTI, MTE2 and MTE4, LSE2, ECV, WFxT; no SSBS, no SPECRES ([`sysctl.txt:46-93`](../hardware/apple-m5-j813-sysctl.txt#L46-L93 "FEAT_PAuth2")) |
| Storage | APPLE SSD AP1024Z, 1 TB |
| Panel | 2560x1664, Parade DP855 timing controller on `spi4@95110000` ([`adt.tsv:22`](../hardware/apple-m5-j813-adt.tsv#L22 "DP855")) |
| Wireless | Apple N1 (`centauri`), PCIe 106b:1901/1902/1903 behind `apcie@B0000000` ([`adt.tsv:45`](../hardware/apple-m5-j813-adt.tsv#L45 "centauri")) |

## Rows

The program these rows serve, in order and with the evidence each needs,
is in [the Apple roadmap](../roadmap/apple.md): A-CPU and A-SME are its
row 1, A-AIC row 2, A-RTK row 3, A-NVMe row 4, A-FB and A-DCP row 5, A-IN
row 6, A-PWR row 7, A-USB row 8 and A-NET row 9; A-DART is under every
row that does DMA.

## Parts

- [Rows A-CPU to A-FB: cores, interrupts, DART, RTKit, storage, framebuffer](m5-map-core.md)
- [Rows A-IN to A-SME: input, power, USB, wireless, display, SME](m5-map-io.md)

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
