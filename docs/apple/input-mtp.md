# The keyboard and trackpad: bringing MTP up

This page covers the start of the MTP coprocessor, the HID transport packets
it exchanges, and the events and reports that come out.

## Bringing MTP up

`mtp::start` (`src/arch/aarch64/apple/mtp/driver.rs`) gives MTP its own
IOMMU domain, attached to the DART and stream the tree names, and every
buffer its RTKit asks for is mapped there (`coproc_memory.rs`); nothing
is mapped one to one or bypasses the DART. MTP mailbox and DockChannel windows
are mapped as device memory by the boot, with the interrupt controller
(`mmu::boot_devices`), and the driver reaches them at their device alias. On the M5 the stream is 0, as
the ADT `mapper-mtp` gives it; the M2 tree of Asahi Linux uses 1. The stage
takes the stream from the ADT of the machine.

`mtp_bring_up.rs` wakes RTKit and polls until it runs, for at most 2
seconds by the monotonic clock and at most 2^20 polls, so the wait always
ends. On a crash, a refused message or a timeout every run is unmapped,
then freed, and then the domain is dropped, which turns the stream off and
frees its tables. A run whose unmap failed is never freed.

The layout is that of Asahi the Linux driver (AsahiLinux/linux at 201be96,
`drivers/soc/apple/dockchannel.c`). A DockChannel has a config window and
a data window; the device tree gives both, and the size of the FIFO as
`apple,fifo-size`.

| Register | Window | Offset | Use |
|---|---|---|---|
| TX threshold | config | 0x0 | free bytes at which the TX interrupt fires |
| RX threshold | config | 0x4 | held bytes at which the RX interrupt fires |
| TX8 | data | 0x4 | one byte out |
| TX32 | data | 0x10 | four bytes out, little-endian |
| TX free | data | 0x14 | bytes the FIFO toward MTP has room for |
| RX8 | data | 0x1c | one byte in, in bits 15:8 |
| RX32 | data | 0x28 | four bytes in, little-endian |
| RX count | data | 0x2c | bytes the FIFO from MTP holds |

`send` puts in as much of a message as TX free allows, words first and
the remainder as bytes, and says how much went. `recv` takes out as much
as RX count holds and the buffer takes, words first. Neither waits: with
nothing to move, each arms its threshold, half the FIFO or what is left,
as Linux does, and returns 0. A count is believed no further than the
FIFO size or the buffer of the caller.

## The HID transport packets

MTP frames its HID traffic as Asahi the Linux `dockchannel-hid.c` (at
201be96) reads and writes it:

| Bytes | Field |
|---|---|
| 0 | header length, 8 |
| 1 | channel: 0x11 commands and their replies, 0x12 reports |
| 2-3 | body length, little-endian, whole words |
| 4 | sequence |
| 5 | interface, below 16 |
| 6-7 | padding |
| body | for a command: flags, a byte, the message length le16, a return code le32, then the message padded to words |
| last 4 | the word that makes every word of the packet sum to 0xffffffff |

`rest_len` says how many bytes follow a received header, after checking
its length, its body length and its interface; `decode` checks the whole
packet and its sum. A packet with a header of another length, a body not
whole words, an interface of 16 or more, too few bytes or a wrong sum is
refused. Linux logs an interface past its table and indexes it all the
same; here it is refused before anything reads it. `encode_cmd` frames a
command, and `sub_header` reads those of a reply.

## Events and reports

On the report channel, a sub-header whose flags have 0 in their top two
bits carries an input report. From interface 0 it is an event about the
transport; from any other interface, a report of the device of that interface.

| Event | First byte | Carries |
|---|---|---|
| init | 0xf0 | the interface, its name (16 bytes, NUL padded), whether more init packets follow, then blocks |
| ready | 0xf1 | the interface now ready |
| GPIO command | 0xa0 | the interface, the GPIO and the command (3 pulses it) |

The blocks of an init event are each a le16 type, a le16 length and that many
bytes: 0 the HID descriptor of the interface, 1 a GPIO it needs (an id and a
32-byte name), 2 the terminator, 7 its product name, NUL terminated. The
blocks end at the terminator or at a block longer than what is left. An
interface of 16 or more, or a field cut short, is refused.

## The start

Each interface MTP announces is enabled once its announcement is whole:
STM at once, every other only after STM says it is ready, as Linux
does. Commands go to interface 0 one at a time as feature report sets
(flags 0x80): enable is `0xb4, interface`. A reply closes a command only
if it carries the sequence of the command, flags and first byte; a timeout
closes it as failed; the sequence moves on either way. A GPIO command is
pulsed only for the GPIO its interface asked for, with command 3, and
acknowledged with 0; any other is acknowledged with 0xe000f00d, as Linux
answers it. Without a GPIO the kernel can pulse (`gpio_pulse` unset, as
it is until a GPIO driver for MTP exists), every GPIO command is refused:
an acknowledgement says only what was done.
