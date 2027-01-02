# The USB-C ports: what a driver needs

Facts for a driver of the two USB-C ports as USB 2 hosts, written down
before the code. They come from the device tree of macOS 26.7.3 (25G342)
and from what its USB driver does, read on the reference machine on
2027-01-01; the tunable values come from the running macOS 26.6 (25G72).
No driver uses them yet, and none of it has been tried on an M5 by NØNOS.
A point marked *inferred* is a conclusion, and no register is written from
one. Earlier chips, and how a wrong order kills a port: [usb-sources.md](usb-sources.md).

## Windows

The nodes of the ports are in [the M5 map](m5-map-io.md). Port 1, left
front, is `usb-drd0` ([`adt.tsv:159`](../hardware/apple-m5-j813-adt.tsv#L159 "usb")); port 2 is `usb-drd1`, the same at
+0x8000000. Below, C is window 0 of the controller node at 0x402280000, G
window 1 at 0x402200000, W window 3 at 0x402a84000, P window 0 of the PHY
at 0x402a90000 and E its window 1 at 0x402800000.

The DART of a port has two instances, 16 streams and 16 KiB pages. The
controller is stream 1, in a space from 0x10000004000, 0xffff0000 long.

## Power domains

| Port | Always on | Common | Controller | Virtual: PHY, DART |
|---|---|---|---|---|
| 1 | 0xd5 | 0x45, under 0x3b | 0xd6, under 0x45 and 0xd5 | 0x138 on 0xd5, 0x145 on 0xd6 |
| 2 | 0xd7 | 0x46, under 0x3b | 0xd8, under 0x46 and 0xd7 | 0x139 on 0xd7, 0x146 on 0xd8 |

The parents of port 2 are inferred from port 1.

## The USB 2 PHY as a host

Each step is a 32-bit read, change and write, in this order.

1. Apply `tunable_USB2PHY_DFLT` and then `tunable_USB2PHY_HOST` of the PHY
   node to P. An entry is three little-endian words: offset, mask, value.
   The offset is the low 27 bits, signed. The masked bits are replaced.
2. Wait 10 ms.
3. P+0x04: clear bit 3, the analog power-down. Wait 10 µs.
4. P+0x04: clear bit 0, the PHY reset, then bit 1, the port reset.
5. E+0x00: set bits 0 and 3 in one write, which starts a clock counter.
6. P+0x04: set bit 2, which takes the register bus out of reset.
7. P+0x1c: clear bit 29, the bus clock gate, then bit 30, the reference
   clock gate.
8. Wait 30 µs and read E+0x20. A value other than 0 says that the PHY clock
   runs.
9. Wait 5 ms. P+0x00: set the low three bits to 2.

To stop: if P+0x04 bit 1 is clear, set it and wait 5 ms; P+0x00 low three
bits to 4; P+0x04 set bit 3, then bit 0; P+0x1c set bit 29, then bit 30.
For three of its disconnect reasons, and only for the kind of USB 2
repeater these ports name, macOS resets the port side of the running PHY:
P+0x04 bit 1 set, 5 ms, cleared.

## The controller

W+0x1c bit 0 releases the reset of the controller and bit 4 is its clamp.

1. Clear bit 0, then set bit 4.
2. Start the PHY as above.
3. Clear bit 4, then set bit 0.
4. When the low two bits of W+0x0c are not 2, wait for G+0x28 bit 30, in
   steps of 1 ms, at most 100 ms.

The soft reset clears C+0xc200 bit 6 and C+0xc2c0 bit 17, sets C+0xc110
bits 13:12 to 1, the host role, polls G+0x00 bit 15 until it is clear in
steps of 20 µs, and puts bits 17 and 6 back. It also sets W+0x20 bit 15.
That these offsets are in C is inferred.

The node carries more tunables, in the same entry format, applied in this
order; one that is missing is no error:

| Tunable | Base |
|---|---|
| `BULK_FABRIC_DEFAULT` | window 6 |
| `PIPE_HANDLER_DEFAULT`, `PIPE_HANDLER_HOST` | W |
| `PWR_CTRL_DEFAULT` | window 5 |
| `DRD_USB31_GBL_DEFAULT`, `DRD_USB31_GBL_HOST` | C+0xc100 |
| `DRD_CIO_REGS_DEFAULT` | C+0xcd20 |
| `DRD_USB31_DBG_DEFAULT` | C+0xd800 |
| `DRD_USB31_CFG_HOST` | G |
| `LINK_REGS_DEFAULT`, `AUSBC_DEBUG_DEFAULT` | windows 7 and 8 |

C+0xc680 bit 13 is cleared after them. `tunable_AUSBC_BULK_FABRIC` and
`tunable_ATC_LINK_REGS` have entries of 24 bytes and are not read this way.

## USB 2 alone

The pipe is then on a dummy PHY. That this is the path without USB 3 is
inferred. All of it is in W:

1. +0x04: clear bits 3:1. +0x00: set bit 0, then bit 2. +0x10: set bit 0.
2. Wait for +0x14 bit 0, in steps of 1 ms, at most 150 ms.
3. +0x20: low four bits to 2, until they read 2 and bit 12 is set.
4. +0x0c: clear bits 6:4, low two bits to 2, then set bit 6.
5. +0x00: clear bit 0, then bit 2. +0x10: clear bit 0.

## What is plugged in

A port controller on `nub-spmi-a0` answers for each port: SPMI address 0xC
for port 1, 0xA for port 2 ([`adt.tsv:173`](../hardware/apple-m5-j813-adt.tsv#L173 "hpm0")). The one at 0x8 is the charging
port and is left alone.

To read register R of the chip: write R to SPMI register 0x00; poll 0x00 in
steps of 1 ms, at most 1000 times, until bit 7 is clear and the low seven
bits are R; read the length from 0x1f and at most 64 bytes from 0x20.

| Register | Holds | Bits, inferred |
|---|---|---|
| 0x1a | status, 4 bytes | 0 plugged in; 3:1 connection; 5 and 6 power and data role |
| 0x5f | data status, 4 bytes | 0 data connection; 1 flipped; 4 USB 2; 5 USB 3 |
| 0x14, 0x16, 0x18 | events, their mask, and where they are cleared | byte 0 bit 1 of 0x14 is counted as a plug by macOS |

The chip sleeps with an empty port. macOS wakes it by the bus command 0x13,
which has no payload, and waits for its wake interrupt, the third of the
node, at most 2000 ms, or 100 ms without one. Whether it is awake when
iBoot hands over is not known. An unanswered select says nothing about the
port.

## Not known

- Who sets up the USB 2 repeater: macOS attaches no driver here to the
  kind in `usb-repeater`, so most likely the port controller firmware. If
  the PHY clock runs and no device is seen, it is the first suspect.
- Where the clock counter is: E here, [another window on the M4](usb-sources.md#conflicts-that-are-open).
