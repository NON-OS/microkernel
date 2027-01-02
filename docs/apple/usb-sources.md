# The USB-C ports: what public sources say, and for which chip

The M5 facts of the ports are in [usb-ports.md](usb-ports.md). This page holds
what public projects know of the same blocks, with the chip each statement
was seen on, and where the two differ. A fact of another chip writes no
register of the M5: it says what to look for.

Sources, read on 2027-01-02: **L** is AsahiLinux/linux at 7ca6b7fb9274, with
`dts` for `arch/arm64/boot/dts/apple` and `tipd` for
`drivers/usb/typec/tipd`; **M** is AsahiLinux/m1n1 at e7183b642483; **D** is
AsahiLinux/docs at 91f1406b16b0. No code of theirs is used.

No public source starts a USB-C port of an M5: USB, its DART, the port
controllers and SPMI are marked as not being worked on (D,
the M5 page of its feature support, lines 28 to 56), and the M5 tree has none of
their nodes (L `dts/t8142.dtsi`). M1 to M4 are supported.

## Conflicts that are open

| Point | M5, from macOS | Linux | Seen on |
|---|---|---|---|
| Clock counter of the USB 2 PHY, bits 0 and 3 | 0x402800000 | offset 0 of 0x403000000 (L `dts/t8132.dtsi:739-747`, `drivers/phy/apple/atc.c:1848-1852`) | M4 |
| Clock field of the pipe switch, W+0x0c | bits 6:4, bit 6 for the dummy | bits 5:3, bit 5 for the dummy (L `atc.c:471-476`) | M1 to M4 |
| Overrides cleared at W+0x04 | bits 3:1 | bits 2:1 (L `atc.c:1258`) | M1 to M4 |
| W+0x20 set for the dummy | before the switch moves | after it (L `atc.c:1268-1278`) | M1 to M4 |
| PHY off | port reset first, 5 ms, bit 2 of P+0x04 left | isolation first, 10 µs a step, bit 2 cleared (L `atc.c:1778-1797`) | M1 to M4 |
| Host role of the PHY | not listed as a write | P+0x08 bits 14:12 set before power on (L `atc.c:2008`, `drivers/usb/dwc3/dwc3-apple.c:227-236`) | M1 to M4 |
| VBUS told as present | not listed as a write | P+0x08 bits 3:0 set (L `atc.c:1833`) | M1 to M4 |
| Reset of the controller core | polls G+0x00 bit 15 | bit 30 of C+0xc704 (L `drivers/usb/dwc3/core.c`, `dwc3_core_soft_reset`) | M1 to M4 |

The M4 has a window at the M5 address of the PHY common block and none at
0x402800000, so the first row can be a block that moved or a second one. The
tunables of the M5 may hold the two writes to P+0x08; their values are not
on file.

## A wrong order can cost the port

Seen on M1 to M4 and written in L `dwc3-apple.c:19-69`:

- The PHY gets its role first, then the controller core starts, then the
  pipe moves, and xHCI comes last. Down is the reverse.
- The port controller chip resets the USB 2 repeater at each plug and
  unplug. The PHY must be reset after it, or only the first device plugged
  in works. Linux takes the port down at every unplug for this reason.
- After a wrong order the port is dead until PHY and controller are reset,
  or until the whole chip is, and some states end in a watchdog reset after
  a few seconds. That was seen mostly with USB4 and Thunderbolt.

So the first bring-up on an M5 can leave a port dead until a restart. It is
tried on a port with nothing of value on it, and never on the charging one.

## Where the blocks are

| Block | M4 (L `dts/t8132.dtsi:700-810`) | M5 tree |
|---|---|---|
| Controller, port 1 | 0x402280000, its own registers from +0xcd00 | the same |
| DART | stream 0 on 0x402f00000 and stream 1 on 0x402f80000 | both windows; macOS names stream 1 |
| USB 2 PHY, pipe switch | 0x402a90000, 0x402a84000 | the same |
| PHY common block | 0x403000000 | the same |
| Port 2 | +0x8000000 | the same |

The power registers of the M5 are public (L `dts/t8142-pmgr.dtsi:206-220`,
`:1046-1078`, bases in `dts/t8142.dtsi:217` and `:274`):

| Port | Common | Always on | Controller, under both |
|---|---|---|---|
| 1 | 0x3807002c8 | 0x3882800c8 | 0x3882800d0 |
| 2 | 0x3807002d0 | 0x3882800d8 | 0x3882800e0 |

This agrees with the parents that were inferred for port 2. The public tree
gives the common domains no parent, where macOS has 0x3b.

## The port controllers

The M4 has the same chips at the same addresses: 0xC for left front, 0xA for
left back (L `dts/t8132-jxxx.dtsi:88-166`). Each has four interrupts there,
plug events, select done, asleep and awake. The M5 tree lists three, without
the one for a select, so a select is polled.

- A read selects, then takes at most 16 bytes a command and 64 in all (L
  `tipd/spmi.c:55-90`). A write goes to 0xa0 (`:92-129`), seen on M3 and M4.
- Linux sends the chip a command that raises its power state when it starts
  (L `tipd/core.c:1103-1127`). That is no read, and the M5 gets none.
- After a plug event Linux waits 500 ms before it acts (L `tipd/core.c:98`,
  `:825-830`), since the lines bounce and the status follows late.
- Register 0x1a also has bit 4 for a turned plug, and 0x5f has bit 7 for the
  data role (L `tipd/tps6598x.h:21-28`, `:191-203`), seen on M1 to M4.

## Tunables

m1n1 takes the table of a PHY by its first compatible name alone (M,
`kboot_atc.c`, lines 477 to 487), and the first of the M5 is in no table. Its list
for earlier chips is no source for the M5.
