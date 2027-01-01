# M5 coprocessors: the mailbox and RTKit messages

This page covers the two FIFOs of the ASC mailbox and the RTKit messages
carried through them.

## The mailbox

The layout is that of the Linux driver for `apple,asc-mailbox-v4`
(`drivers/soc/apple/mailbox.c`, torvalds/linux master). Offsets are from
the window of the mailbox itself as the device tree gives it
([`asc_mailbox.rs:19`](../../src/arch/aarch64/apple/asc_mailbox.rs#L19 "asc")):

| Register | Offset | Width |
|---|---|---|
| A2I control (toward the coprocessor) | 0x110 ([`:42`](../../src/arch/aarch64/apple/asc_mailbox.rs#L42 "A2I_CONTROL")) | 32 |
| I2A control (from the coprocessor) | 0x114 ([`:43`](../../src/arch/aarch64/apple/asc_mailbox.rs#L43 "I2A_CONTROL")) | 32 |
| A2I send, first and second word | 0x800, 0x808 ([`:44`](../../src/arch/aarch64/apple/asc_mailbox.rs#L44 "A2I_SEND0")) | 64 |
| I2A receive, first and second word | 0x830, 0x838 ([`:46`](../../src/arch/aarch64/apple/asc_mailbox.rs#L46 "I2A_RECV0")) | 64 |

FULL is bit 16 and EMPTY is bit 17 of each control register
([`asc_mailbox.rs:48`](../../src/arch/aarch64/apple/asc_mailbox.rs#L48 "CONTROL_FULL")). [`send`](../../src/arch/aarch64/apple/asc_mailbox.rs#L88 "send") writes
nothing while A2I reads FULL. Otherwise it issues a store barrier (`dmb
oshst`, [`asc_window.rs:67`](../../src/arch/aarch64/apple/asc_window.rs#L67 "dmb"), the barrier Linux `rtkit.c` issues before each send) and writes
the first word, then the second, which posts the message. [`recv`](../../src/arch/aarch64/apple/asc_mailbox.rs#L100 "recv") reads
nothing while I2A reads EMPTY. Otherwise it reads the first word, then the
second. The low 32 bits of the second word name the endpoint. A value of 0x100
or more names none, and the pair is returned as `NotAMessage`
([`from_words`](../../src/arch/aarch64/apple/rtkit.rs#L67 "from_words")). The ASC
variant has no interrupt registers of its own.

A register is an [`AscReg`](../../src/arch/aarch64/apple/asc_mailbox.rs#L34 "AscReg"), a type only `asc_mailbox.rs` can make. Its six
values are each aligned to their width and inside the 0x840-byte window
([`WINDOW_LEN`](../../src/arch/aarch64/apple/asc_mailbox.rs#L51 "WINDOW_LEN")), so no read or write through the type leaves the window.

## RTKit messages

The fields are those of the Linux driver (`drivers/soc/apple/rtkit.c` and
`rtkit-internal.h`). A management message carries its type in bits 59:52
([`mgmt`](../../src/arch/aarch64/apple/rtkit.rs#L102 "mgmt"), [`mgmt_type`](../../src/arch/aarch64/apple/rtkit.rs#L123 "mgmt_type")):

| Type | Message | Fields |
|---|---|---|
| 1 | HELLO | min version 15:0, max 31:16 |
| 2 | HELLO reply | the version, in both fields ([`hello_ack`](../../src/arch/aarch64/apple/rtkit.rs#L127 "hello_ack")) |
| 5 | start endpoint | endpoint 39:32, flag bit 1 ([`start_endpoint`](../../src/arch/aarch64/apple/rtkit.rs#L140 "start_endpoint")) |
| 6, 7 | IOP power state, its acknowledgement | state 15:0 |
| 8 | endpoint map and its reply | base 34:32, bitmap 31:0, last bit 51 ([`epmap_reply`](../../src/arch/aarch64/apple/rtkit.rs#L134 "epmap_reply")) |
| 0xb | AP power state and its acknowledgement | state 15:0 |

Versions 11 and 12 are spoken ([`rtkit.rs:45`](../../src/arch/aarch64/apple/rtkit.rs#L45 "VERSION_MIN")). Power states are OFF 0x00, SLEEP
0x01, QUIESCED 0x10, ON 0x20, IDLE 0x201 and INIT 0x220
([`rtkit.rs:50-56`](../../src/arch/aarch64/apple/rtkit.rs#L50-L56 "OFF")). The IOP power counts as ON by its low byte alone, as Linux
compares it ([`rtkit_boot.rs:62`](../../src/arch/aarch64/apple/rtkit_boot.rs#L62 "ON")); the AP power answered must be ON whole
([`rtkit_boot.rs:105`](../../src/arch/aarch64/apple/rtkit_boot.rs#L105 "power::ON")).

Endpoints below 0x20 are RTKit ([`APP_FIRST`](../../src/arch/aarch64/apple/rtkit.rs#L41 "APP_FIRST"), [`system`](../../src/arch/aarch64/apple/rtkit_system.rs#L71 "system")):

- **Crash log (1), syslog (2), I/O report (4):** a buffer request is type 1,
  with pages of 4 KiB in bits 51:44 and the device address in bits 43:0
  ([`rtkit_system.rs:88`](../../src/arch/aarch64/apple/rtkit_system.rs#L88 "BufferRequest")).
- **OS log (8):** its own layout. The type is in bits 63:56, the size in
  bytes in 55:36, and the device address in pages in 35:0
  ([`rtkit_system.rs:78`](../../src/arch/aarch64/apple/rtkit_system.rs#L78 "OslogBufferRequest")).
- **Syslog:** init (type 8) gives the entry count in bits 7:0 and the
  message size in 31:24; each entry is 0x20 bytes plus that size
  ([`entry_size`](../../src/arch/aarch64/apple/rtkit_system.rs#L65 "entry_size")). A log message (type 5) is acknowledged by
  a message of the same type and index ([`syslog_ack`](../../src/arch/aarch64/apple/rtkit_system.rs#L123 "syslog_ack")).
- **I/O report:** types 0x8 and 0xc must be echoed as they came. The Linux
  source notes that the coprocessor hangs otherwise
  ([`rtkit_system.rs:94`](../../src/arch/aarch64/apple/rtkit_system.rs#L94 "Echo")).
