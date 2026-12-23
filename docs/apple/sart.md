# The SART of the M5 SSD

This page is for whoever writes the driver of the internal SSD. It says what is known of the filter that bounds the DMA of its controller, what one read of that filter could show, and what stays unproven. The driver refuses it by name ([ans.md](ans.md)), so NØNOS touches no entry and starts no DMA on the SSD controller.

ANS, the controller of the internal SSD, has no DART. A SART stands in its place: a list of physical ranges the controller may reach. The node is `sart-ans@75C50000`, compatible `sart,coastguard` ([`adt.tsv:127`](../hardware/apple-m5-j813-adt.tsv#L127 "sart-ans")). No public source describes that variant.

## Known from the machine

Read with `ioreg` under macOS 26.6 (25G72) on a MacBook Air M5 (J813), 2026-12-23. Nothing was written, and no register was read.

| Property | Value |
|---|---|
| `sart-version` | 3 |
| `sart-throttle-version`, `sart-throttle-offset` | 4, 0x10 |
| `sart-power-reg-offset`, `power-canary-offset` | 0x13e8, 0 |
| `sart-power-managed` | present |
| Windows | 0x275c50000 + 0xc000, 0x275d44000 + 0x4000, 0x275cc0000 + 0x4000 |

The first two windows are named by no other property, so which window an offset counts from is not known. The third starts where the fourth window of `ans` does.

## Known from other systems

| Version | Flags | Address | Size | Source |
|---|---|---|---|---|
| 0, 2 | 0x00 + 4n, with the size | 0x40 + 4n | in the flags word | Linux v6.18 drivers/soc/apple/sart.c; m1n1 src/sart.c |
| 3 | 0x00 + 4n | 0x40 + 4n | 0x80 + 4n | the same two |
| 4 | 0x00 + 4n | 0x60 + 4n | 0xc0 + 4n | Linux commit 01098fba87a0, for T6050 alone; m1n1 src/sart.c |

Each has 16 entries, n from 0 to 15, and counts addresses and sizes in 4096-byte pages. The m1n1 file is that of commit 1c6e5d8914628250709350418546f6bdc426f8cd. It picks the layout by `sart-version` and nothing else, and names no `coastguard`. Linux names the SARTs of T8015, T8103, T6000 and T6050.

So version 3 is the layout to test first. It is not a finding, for two reasons:

- The variant has a name of its own, a throttle, a power register and a canary. None of the versions above has any of them.
- If `sart-throttle-offset` counts from the first window, 0x10 is the flags word of entry 4 in the version 3 layout. Both cannot hold then.

## What one read could show

The `iop-ans-nub` node says the firmware of ANS is loaded before the system starts, so the filter should hold an entry for its memory. The node names that range: 0x105da3f8000 for 0x25800000 bytes on the boot read above. In the version 3 layout one n then has all three:

| Word | Expected on that boot |
|---|---|
| 0x00 + 4n | not zero |
| 0x40 + 4n | 0x105da3f8 |
| 0x80 + 4n | 0x25800 |

The read is 48 words, 0x00 to 0xbf of the first window, 32 bits each, once, with the range taken from the tree of that same boot.

| Result | Meaning |
|---|---|
| One n matches all three words | version 3 places addresses and sizes in this window |
| The address at 0x60 + 4n | the version 4 layout, whatever the property says |
| No match | the layout is not known, and the work on the driver stops there |

The read has a cost to weigh first. The filter is power managed: a read of a block without power can raise an SError. No source says that a read of these words is free of side effects. macOS gives a program no way to make it, so it belongs in the NØNOS stage or kernel on the bare machine. It is a run on the internal SSD hardware and waits for the approval of the owner.

## What no read can show

- that a write to an entry takes effect, or that an entry can be locked;
- that the flags mean what they mean in version 3;
- that the controller is refused outside the entries, the one property DMA rests on;
- what the throttle, the power register and the canary do to a request.

These take writes and a transfer that must be refused. The disk of that controller also holds macOS, so none of them is planned here.

## The rule until then

No SART entry is written and no ANS queue is started. A driver for ANS is built and tested against a model alone, and says on a real machine that the SSD is not driven.
