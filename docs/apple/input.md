# The keyboard and trackpad

On the MacBook Air M5 the keyboard and trackpad sit behind MTP, a
coprocessor (`mtp@84600000`, `iop,ascwrap-v6`) that speaks HID to the
application processor over a DockChannel (`dockchannel-mtp@84B00000`,
`dockchannel,t8002`). Its DMA goes through `dart-mtp@84800000`. This page
covers the DockChannel; MTP itself is started as every coprocessor is
([coprocessors.md](coprocessors.md)).

| File | What it holds | Touches hardware |
|---|---|---|
| `src/arch/aarch64/apple/dockchannel.rs` | the byte FIFOs of the DockChannel, polled | no |
| `src/arch/aarch64/apple/dockchannel_window.rs` | Its config and data registers over device memory, each access checked against its window | yes |
| `src/arch/aarch64/apple/dchid_frame.rs` | the packets of the HID transport: header, checksum, commands | no |
| `src/arch/aarch64/apple/dchid_event.rs`, `dchid_event_blocks.rs` | What a packet says: events about the transport, or a device report | no |
| `src/arch/aarch64/apple/dchid_start.rs`, `dchid_start_cmd.rs`, `dchid_start_types.rs` | The start of the transport: interfaces enabled, commands sent and answered, GPIO commands | no |
| `src/arch/aarch64/apple/dchid_pump.rs` | The transport run over the DockChannel: packets in and out, routed | no |
| `src/arch/aarch64/apple/hid_relay.rs` | The bounded channel that hands the descriptor of each interface and reports to the HID capsule | no |

## From the ADT to the kernel

The first stage reads MTP and its DockChannel (`adt_mtp.rs`) and writes
them into the kernel tree (`kernel_tree_mtp.rs`):

| Node written | From | Holds |
|---|---|---|
| `mailbox@…`, `apple,asc-mailbox-v4` | the first window of `mtp` | the ASC mailbox, 0x8000 into it, as m1n1 `asc.c` (1c6e5d8) takes it |
| `input@…`, `apple,dockchannel-hid` | `dockchannel-mtp` windows 2 and 3 | `config` and `data`, and `apple,fifo-size` |

`dockchannel-mtp` has six windows on the M5. They lie at the offsets
Asahi the Linux t8112 tree (at 201be96) gives the same block: 0 (not named
there), 0x14000 the interrupt registers, 0x30000 config, 0x34000 data,
0x28000 and 0x2c000 the side of the coprocessor. A node whose windows lie
elsewhere is refused, not guessed at. Both nodes carry the `iommus` of MTP
mapper (`mapper-mtp`, stream 0 on the M5, where the M2 tree of Asahi uses 1),
and neither is written unless the DART of that mapper is one the stage kept, or
when MTP and the transport name different mappers.

The kernel reads them back with `arch::fdt::find::mtp`: one node of each,
windows large enough for the registers the drivers reach, a FIFO of 1 to
0x10000 bytes, and one `iommus` entry, the same DART and stream on both;
anything else is refused.

## Running the transport

`Pump::step` (`dchid_pump.rs`) runs one round. It sends what the start has
queued, a packet at a time, resumed where the FIFO filled. It takes in
what the FIFO holds, a header and then the rest that header says, into a
buffer of the largest packet a header can describe (8 + 0xfffc + 4
bytes). A whole packet is decoded: a reply closes the command it answers,
an event goes to the start, a device report to the caller. A packet
refused, a header out of form or a wrong sum, is counted and dropped, and
reading goes on from the next byte. A command unanswered for a second,
The Linux `COMMAND_TIMEOUT_MS`, fails.

## To the HID capsule

No HID decoding runs in the kernel: a report descriptor and a report are
bytes from a device, and their parser belongs outside the kernel. MTP
driver is a transport. It hands the descriptor of each interface and raw
reports to the HID capsule, which decodes them with the same keyboard and
touchpad decoders it uses for USB and posts key and pointer events to the
the input ring of kernel as it does today.

The hand-over is `hid_relay.rs`: one producer, one reader, 128 KiB. A
record is the kind (1 descriptor, 2 report), the interface, the length
le16, a sequence le32, then the bytes. A record that does not fit what is
free is refused whole and counted, never cut short and never written over
one unread; the sequence counts every record offered, so the reader sees
the gap.

`mtp::Running` (`mtp/run.rs`) holds MTP once it is up. Each poll serves
its RTKit session and runs the HID transport; every interface
descriptor and report goes into `mtp::RELAY`, which is made when MTP
comes up and closed when it goes down. Messages MTP sends on its own
RTKit endpoints carry nothing the kernel uses and are dropped. Taking MTP
down closes the relay, unmaps its runs, frees them, then drops its
domain.

The decoders are split from the USB transport (`userland/hid_decode`).
Not yet built: the capability and call that give the HID capsule the
reading end and its manifest entry, the capsule MTP front end, and a
decoder for the Apple multitouch reports of the trackpad, which are not a
generic HID digitizer (Asahi Linux hands them to `hid-magicmouse`).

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

## What is shown, and what is not

| Property | Shown by |
|---|---|
| Bytes out in order, never past the room, the size of the FIFO or the message; bytes in in order, never past the count, the size of the FIFO or the buffer; an empty FIFO arms its threshold | `dockchannel_tests.rs`; fuzz target `dockchannel` |
| A command framed as Linux frames it reads back whole; a packet not whole and right is refused | `dchid_frame_tests.rs`; fuzz target `dchid_frame` |
| Events on interface 0 and reports on the others; init blocks to the terminator, each inside the packet; interfaces below 16 | `dchid_event_tests.rs`; fuzz target `dchid_event` |
| STM enabled first and the rest after it is ready; one command out at a time, closed only by its own reply or a timeout; GPIO pulsed only when asked for | `dchid_start_tests.rs`; fuzz target `dchid_start` |
| Packets taken whole a few bytes at a time; STM enabled and its reply closing the command; reports to the caller; a refused packet counted and the next read; a command failing after a second; only whole command packets written | `dchid_pump_tests.rs`; fuzz target `dchid_pump` |
| Records out whole and in order; one that does not fit refused whole, counted, and seen as a gap; a buffer too small leaves the record | `hid_relay_tests.rs`; fuzz target `hid_relay` |
| Bring-up keeps its buffers mapped once RTKit runs; a crash injected after buffers were given, or a timeout, leaves no device address mapped and no memory held; only the runs said kept stay mapped | `mtp_bring_up_tests.rs`; fuzz target `mtp_bring_up` |

Fuzz runs with `cargo fuzz run <target> -- -max_total_time=60` in
`userland/apple_proofs/fuzz`: `dockchannel` 5.4 million inputs and
`dchid_frame` 10.3 million, `dchid_event` 8 million, `dchid_start` 2
million, `mtp_bring_up` 7.6 million and `dchid_pump` 3 million, none
failing.

Not yet shown:

- the interrupt window of the DockChannel (mask at 0x0, flags at 0x4), through
  which TX and RX are signalled;
- the firmware of the trackpad, which the transport sends to the multi-touch
  interface and which comes from macOS;
- the keyboard and trackpad reports read through each interface HID
  descriptor;
- a run on the M5.
