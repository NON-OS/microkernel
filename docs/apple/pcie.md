# The PCIe host in front of the wireless chip

This page is for someone who wants to bring up the Apple PCIe host of the M5:
which facts about it are known, which can still be read on the machine from
macOS, and which no source gives. NØNOS has no driver for it.

The M5 has three PCIe hosts. `apcie` has three ports and one bridge, with the
N1 wireless chip behind it ([n1.md](n1.md)). `apciec0` and `apciec1` carry USB4 and are not
this page.

## What the M5 says

Read under macOS 26.7.3 on the M5, from its registry and from how its driver
uses what it finds there. No register was read. Addresses are as the cores
see them. Rows with a link are also in the tree, where the row of `apcie` is
cut after window 5 ([`adt.tsv:47`](../hardware/apple-m5-j813-adt.tsv#L47 "apcie")).

| Window | What it is | Address | Length |
|---|---|---|---|
| 0 | configuration space | 0x1cb0000000 | 0x10000000 |
| 1 | root complex, common part | 0x48c000000 | 0x4000 |
| 2 | PHY, common part | 0x48f000000 | 0x40000 |
| 3 | PHY, second part, inside 2 | 0x48f020000 | 0x4000 |
| 4 | PHY IP | 0x48f040000 | 0x20000 |
| 5 | AXI to the fabric | 0x48e000000 | 0x1000000 |
| 6 | PCIe clock generator | 0x48d044000 | 0x4000 |
| 7 | always-on part of the PHY | 0x48d980800 | 0x4000 |

Each of the three ports has six more, from window 8 + 6 x port:

| In the set | What it is | Port 0 | Next port | Length |
|---|---|---|---|---|
| 0 | port | 0x488028000 | + 0x1000000 | 0x8000 |
| 1 | link state, debug | 0x48803c000 | + 0x1000000 | 0x4000 |
| 2 | PHY lane, inside window 2 | 0x48f010000 | + 0x4000 | 0x4000 |
| 3 | interrupts to AXI | 0x488024000 | + 0x1000000 | 0x4000 |
| 4 | link speed, debug | 0x488048000 | + 0x1000000 | 0x4000 |
| 5 | link recovery, debug | 0x488044000 | + 0x1000000 | 0x4000 |

| Fact | Value |
|---|---|
| Interrupts | 1462, 1471, 1480; one for each port is an inference |
| Messages | 96 vectors from 1741, 32 of them for the bridge, written to 0xfffff000 |
| Device memory | 0x20000000 at 0xbc0000000, the same on the bus; 0x40000000 at 0xb80000000, 0x80000000 on the bus |
| The bridge | port 0, third generation at most, one lane; 100 from clock to slot reset let go, 100 from there to configuration, units not stated |
| Clock and power gates | 0x4c, 0x4a, 0x6d, 0x6e, 0x90, 0x98, 0x9b, 0x9c |
| DART | `dart-apcie0` at 0x488000000, interrupt 1463, pages of 16 KiB, addresses from 0x10000100000 for 0x3fe00000 ([`adt.tsv:56`](../hardware/apple-m5-j813-adt.tsv#L56 "dart-apcie0")) |
| Streams macOS uses | control 1, alpha 2, beta 3, `piodma` 17 ([`ioservice.tsv:208`](../hardware/apple-m5-j813-ioservice.tsv#L208 "mapper-apcie0-control")) |
| Streams the DART node lists | 16, 17, 18, with 16 and 18 in bypass |

Streams 1 to 3 are not in the list of the DART, and the tree iBoot starts
from does not name them ([dart-units.md](dart-units.md)). The port driver of
macOS writes them to a table that maps each requester to a stream, and a
device has DMA only after that. A stream in bypass reaches all memory: none
may be given to a device. The DART driver puts none in bypass
([`unit.rs:22`](../../src/arch/aarch64/iommu/dart/unit.rs#L22 "never in bypass")).

## What older chips say

Two public sources drive older hosts. torvalds/linux at d50831842cbe,
`drivers/pci/controller/pcie-apple.c`, has two layouts of a port,
`apple,pcie` and `apple,t6020-pcie`. The file pcie.c of AsahiLinux/m1n1 at
e7183b6 starts the controller of chips up to the t8132 and t6040. Neither
names the t8142.

Some of this fits the M5. Linux has the same message address, and m1n1 opens
32 vectors for a port and has the PHY lanes of its ports 0x4000 apart. The
order of the windows does not fit: in m1n1 the t8132 has AXI in 4 and the
fuses in 5, so an index taken from it would reach another block.

## What is missing

| Missing | Why it stops the work |
|---|---|
| The offsets inside each window | No register can be read or written |
| The start of the root complex and of a port, in order | m1n1 has different steps for several chips, so those of one cannot be taken for another |
| Where the requester table is, and its format | Without it DMA stays off |
| Whether iBoot leaves the host powered | A read of a block that has no power is not known to return |

None of these may be guessed, and no register of the host is written before
each has a source.
