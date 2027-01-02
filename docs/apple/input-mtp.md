# The keyboard and trackpad: bringing MTP up

This page covers the start of the MTP coprocessor, the HID transport packets
it exchanges, and the events and reports that come out.

## Bringing MTP up

[`mtp::start`](../../src/arch/aarch64/apple/mtp/driver.rs#L77 "start") gives MTP its own IOMMU domain, attached to the DART
and stream the tree names ([`driver.rs:86`](../../src/arch/aarch64/apple/mtp/driver.rs#L86 "attach_device")), and every buffer its RTKit asks for
is mapped there ([`driver.rs:53`](../../src/arch/aarch64/apple/mtp/driver.rs#L53 "CpuAndMemory")); nothing
is mapped one to one or bypasses the DART. MTP mailbox and DockChannel windows
are mapped as device memory by the boot, with the interrupt controller
([`boot_devices.rs:49`](../../src/arch/aarch64/mmu/boot_devices.rs#L49 "mtp")), and the driver reaches them at their device
alias. The stage takes the stream from the ADT of the machine. Device
addresses come from the `vm-base` and `vm-size` of that DART ([`find`](../../nonos-apple-stage1/src/adt_mtp_range.rs#L26 "find")), past
40 bits on the M5, where that DART reaches them, else from below and
clear of the firmware of MTP; none is cut to fit ([`window`](../../src/arch/aarch64/apple/mtp_range.rs#L40 "window")).

iBoot loads the firmware of MTP and leaves its CPU halted, and a halted CPU
answers no wake. So [`Cpu::start`](../../src/arch/aarch64/apple/asc_cpu.rs#L80 "start") sets the run bit of the ASC window, as
Asahi Linux does for the MTP of the M2 (`drivers/soc/apple/rtkit-helper.c` at
8488d50bbc52), once the stream is attached. The bit that opens the FIFO from MTP
is set before it, and nothing is sent after it until MTP says hello ([`listen`](../../src/arch/aarch64/apple/mtp_bring_up.rs#L77 "listen")).
Both are as macOS 26.7.3 (25G342) was observed to do on this machine, and have not
run on the bare M5. An MTP found running is sent the wake and is never halted.

A kernel that carries the driver of the keyboard starts MTP from the loop of init
([`service.rs`](../../src/arch/aarch64/apple/mtp/service.rs#L44 "step")); any other kernel leaves it alone. No step waits:
[`mtp_bring_up.rs`](../../src/arch/aarch64/apple/mtp_bring_up.rs#L93 "step") takes at most 16 messages and returns, until RTKit runs. From
3 seconds after the start, a step that hears nothing ends it ([`BRING_UP_NS`](../../src/arch/aarch64/apple/mtp_bring_up.rs#L35 "BRING_UP_NS")), and so
does the 1024th message without running ([`BRING_UP_MESSAGES`](../../src/arch/aarch64/apple/mtp_bring_up.rs#L40 "BRING_UP_MESSAGES")). On a crash, a refused
message or a timeout the CPU that was started is halted ([`release`](../../src/arch/aarch64/apple/mtp_hold.rs#L75 "release")), every run is
unmapped, then freed, and then the domain is dropped, which turns the stream off and
frees its tables. A run whose unmap failed is never freed
([`coproc_memory.rs:131`](../../src/arch/aarch64/apple/coproc_memory.rs#L131 "kept")). The keyboard is then off until the next restart.

The boot census shows this: its keyboard row is up once MTP enabled the keyboard and a
driver read from it, until then missing with one sentence and a code ([`words`](../../src/arch/aarch64/apple/mtp_state_words.rs#L33 "words")).
[input-codes.md](input-codes.md) lists the codes. A start that ran out of time is told by what
its CPU and the power states read then ([`why`](../../src/arch/aarch64/apple/mtp_why.rs#L87 "why")), a keyboard that stays away by what the
transport sent, took and answered ([`transport`](../../src/arch/aarch64/apple/mtp_why.rs#L107 "transport")). K34 and K35 tell that the first stage
left MTP out ([`left_out`](../../nonos-apple-stage1/src/kernel_tree_mtp.rs#L44 "left_out")). No key is told.

The layout is that of Asahi the Linux driver (AsahiLinux/linux at 201be96,
`drivers/soc/apple/dockchannel.c`). The device tree gives its config window,
its data window and the size of the FIFO (`apple,fifo-size`).

| Register | Window | Offset | Use |
|---|---|---|---|
| TX threshold ([`dockchannel.rs:44`](../../src/arch/aarch64/apple/dockchannel.rs#L44 "CONFIG_TX_THRESH")) | config | 0x0 | free bytes at which the TX interrupt fires |
| RX threshold | config | 0x4 | held bytes at which the RX interrupt fires |
| TX8 | data | 0x4 | one byte out |
| TX32 | data | 0x10 | four bytes out, little-endian |
| TX free | data | 0x14 | bytes the FIFO toward MTP has room for, in bits 11:0 |
| RX8 | data | 0x1c | one byte in, in bits 15:8 |
| RX32 | data | 0x28 | four bytes in, little-endian |
| RX count ([`dockchannel.rs:51`](../../src/arch/aarch64/apple/dockchannel.rs#L51 "DATA_RX_COUNT")) | data | 0x2c | bytes the FIFO from MTP holds, in bits 15:0 |

[`send`](../../src/arch/aarch64/apple/dockchannel.rs#L85 "send") puts in as much of a message as TX free allows, words first and
the remainder as bytes, and says how much went. [`recv`](../../src/arch/aarch64/apple/dockchannel.rs#L103 "recv") takes out as much
as RX count holds and the buffer takes, words first. Neither waits: with
nothing to move, each arms its threshold, half the FIFO or what is left,
as Linux does ([`threshold`](../../src/arch/aarch64/apple/dockchannel.rs#L118 "threshold")), and returns 0. A count is believed no further than the
FIFO size or the buffer of the caller.

## The HID transport packets

MTP frames its HID traffic as Asahi the Linux `dockchannel-hid.c` (at
201be96) reads and writes it:

| Bytes | Field |
|---|---|
| 0 | header length, 8 |
| 1 | channel: 0x11 commands and their replies, 0x12 reports ([`dchid_frame.rs:33`](../../src/arch/aarch64/apple/dchid_frame.rs#L33 "CHANNEL_CMD")) |
| 2-3 | body length, little-endian, whole words |
| 4 | sequence |
| 5 | interface, below 16 |
| 6-7 | padding |
| body | for a command: flags, a byte, the message length le16, a return code le32, then the message padded to words |
| last 4 | the word that makes every word of the packet sum to 0xffffffff |

[`rest_len`](../../src/arch/aarch64/apple/dchid_frame.rs#L62 "rest_len") says how many bytes follow a received header, after checking
its length, its body length and its interface; [`decode`](../../src/arch/aarch64/apple/dchid_frame.rs#L77 "decode") checks the whole
packet and its sum. A packet with a header of another length, a body not
whole words, an interface of 16 or more, too few bytes or a wrong sum is
refused before anything reads it. [`encode_cmd`](../../src/arch/aarch64/apple/dchid_frame.rs#L95 "encode_cmd") frames a
command, and [`sub_header`](../../src/arch/aarch64/apple/dchid_frame.rs#L122 "sub_header") reads those of a reply.

## Events and reports

On the report channel, a sub-header whose flags have 0 in their top two
bits carries an input report ([`dchid_event.rs:68`](../../src/arch/aarch64/apple/dchid_event.rs#L68 "flags")). From interface 0 it is an event
about the transport; from any other interface, a report of the device of
that interface.

| Event | First byte | Carries |
|---|---|---|
| init ([`dchid_event.rs:36`](../../src/arch/aarch64/apple/dchid_event.rs#L36 "EVENT_INIT")) | 0xf0 | the interface, its name (16 bytes, NUL padded), whether more init packets follow, then blocks |
| ready | 0xf1 | the interface now ready |
| what it asks of the host | 0xa0, 0xb5 | [input-mtp-asks.md](input-mtp-asks.md) |

The blocks of an init event are each a le16 type, a le16 length and that many
bytes: 0 the HID descriptor of the interface, 1 a GPIO it needs (an id and a
32-byte name), 2 the terminator, 7 its product name, NUL terminated
([`dchid_event_blocks.rs:54`](../../src/arch/aarch64/apple/dchid_event_blocks.rs#L54 "kind")). The blocks end at the terminator or at
a block longer than what is left. An interface of 16 or more, or a field cut short, is refused.

## The start

Each interface MTP announces is enabled once its announcement is whole, in the
order they come and whatever becomes of another ([`dchid_start.rs:97`](../../src/arch/aarch64/apple/dchid_start.rs#L97 "enable")), as
macOS 26.7.3 (25G342) was seen to do on the M5. Linux enables STM first and the
rest once it is ready, and whether the firmware needs that is not known. So a keyboard
whose enable failed is asked for once more when STM is ready ([`enable_again`](../../src/arch/aarch64/apple/dchid_again.rs#L27 "enable_again")). A ready event with a status other than 0 is said and not
counted as ready ([`ready_status`](../../src/arch/aarch64/apple/dchid_heard.rs#L44 "ready_status")). Commands go out one at a time. Those of the transport go to
interface 0 as feature report sets (flags 0x80, [`COMM_FLAGS`](../../src/arch/aarch64/apple/dchid_start_types.rs#L28 "COMM_FLAGS")): enable is `0xb4, interface`
([`CMD_ENABLE_INTERFACE`](../../src/arch/aarch64/apple/dchid_start_types.rs#L24 "CMD_ENABLE_INTERFACE")). A driver may send an
interface a command of its own ([`send`](../../src/arch/aarch64/apple/dchid_start_cmd.rs#L50 "send")), such as the request for a
feature report (flags 0x81, [`FEATURE_GET`](../../src/arch/aarch64/apple/dchid_start_types.rs#L30 "FEATURE_GET")); what it answers is kept,
up to 32 bytes, until the driver takes it ([`answered`](../../src/arch/aarch64/apple/dchid_start_cmd.rs#L56 "answered")). A reply closes
a command only if it comes from the interface the command went to, with
its sequence, flags and first byte ([`reply`](../../src/arch/aarch64/apple/dchid_start_cmd.rs#L82 "reply")); a timeout
closes it as failed. Each interface has its own sequence, which moves on
either way. What MTP asks of the host and what it is answered is on
[its own page](input-mtp-asks.md); no event ends the transport.
