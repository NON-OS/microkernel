# Talking to the coprocessors of the M5: the ASC mailbox and RTKit

This page is for someone changing how NØNOS talks to the M5
coprocessors: ANS for the SSD, DCP for the display, SMC, MTP and the rest.
Each runs the Apple RTKit firmware and exchanges 64-bit messages with the
application processor through an ASC mailbox. The code is in
`src/arch/aarch64/apple/`; its host tests and fuzz targets are in
`userland/apple_proofs/`.

## The parts

| File | What it does | Meets the machine |
|---|---|---|
| `asc_mailbox.rs` | Posts and receives messages through the two FIFOs | no: over the `AscRegs` trait |
| `asc_window.rs` | `AscRegs` over a device-memory mapping of the mailbox | yes |
| `rtkit.rs` | Management messages: HELLO, the endpoint map, power states | no |
| `rtkit_system.rs` | Crash log, syslog, I/O report and OS log messages | no |
| `rtkit_endpoints.rs` | The set of endpoints a coprocessor announces | no |
| `rtkit_boot.rs`, `rtkit_out.rs` | The boot handshake as a state machine | no |
| `rtkit_session.rs`, `rtkit_session_system.rs`, `rtkit_session_types.rs` | One coprocessor from wake on: the handshake over the mailbox and the endpoints of RTKit served | no |
| `coproc_memory.rs`, `coproc_memory_types.rs` | The memory RTKit asks for, placed and taken back | no |
| `coproc_memory_kernel.rs` | That memory in an IOMMU domain, from the frame allocator | yes |

Every file but `asc_window.rs` only computes, and is tested and fuzzed
on the host.

```mermaid
flowchart LR
    boot[rtkit_boot: handshake] -->|Message to send| mbox[asc_mailbox]
    mbox -->|send0, send1| win[asc_window: device memory]
    win -->|recv0, recv1| mbox
    mbox -->|Received| parse[rtkit, rtkit_system: parse]
    parse -->|Mgmt| boot
    parse -->|System: buffer, syslog, echo| driver[coprocessor driver]
```

## The mailbox

The layout is that of the Linux driver for `apple,asc-mailbox-v4`
(`drivers/soc/apple/mailbox.c`, torvalds/linux master). Offsets are from
the window of the mailbox itself as the device tree gives it:

| Register | Offset | Width |
|---|---|---|
| A2I control (toward the coprocessor) | 0x110 | 32 |
| I2A control (from the coprocessor) | 0x114 | 32 |
| A2I send, first and second word | 0x800, 0x808 | 64 |
| I2A receive, first and second word | 0x830, 0x838 | 64 |

FULL is bit 16 and EMPTY is bit 17 of each control register. `send` writes
nothing while A2I reads FULL. Otherwise it issues a store barrier (`dmb
oshst`, the barrier Linux `rtkit.c` issues before each send) and writes
the first word, then the second, which posts the message. `recv` reads
nothing while I2A reads EMPTY. Otherwise it reads the first word, then the
second. The low 32 bits of the second word name the endpoint. A value of 0x100
or more names none, and the pair is returned as `NotAMessage`. The ASC
variant has no interrupt registers of its own.

A register is an `AscReg`, a type only `asc_mailbox.rs` can make. Its six
values are each aligned to their width and inside the 0x840-byte window,
so no read or write through the type leaves the window.

## RTKit messages

The fields are those of the Linux driver (`drivers/soc/apple/rtkit.c` and
`rtkit-internal.h`). A management message carries its type in bits 59:52:

| Type | Message | Fields |
|---|---|---|
| 1 | HELLO | min version 15:0, max 31:16 |
| 2 | HELLO reply | the version, in both fields |
| 5 | start endpoint | endpoint 39:32, flag bit 1 |
| 6, 7 | IOP power state, its acknowledgement | state 15:0 |
| 8 | endpoint map and its reply | base 34:32, bitmap 31:0, last bit 51 |
| 0xb | AP power state and its acknowledgement | state 15:0 |

Versions 11 and 12 are spoken. Power states are OFF 0x00, SLEEP 0x01,
QUIESCED 0x10, ON 0x20, IDLE 0x201 and INIT 0x220. A state counts as ON by
its low byte alone, as Linux compares it.

Endpoints below 0x20 are RTKit:

- **Crash log (1), syslog (2), I/O report (4):** a buffer request is type 1,
  with pages of 4 KiB in bits 51:44 and the device address in bits 43:0.
- **OS log (8):** its own layout. The type is in bits 63:56, the size in
  bytes in 55:36, and the device address in pages in 35:0.
- **Syslog:** init (type 8) gives the entry count in bits 7:0 and the
  message size in 31:24; each entry is 0x20 bytes plus that size. A log
  message (type 5) is acknowledged by sending it back.
- **I/O report:** types 0x8 and 0xc must be echoed as they came. The Linux
  source notes that the coprocessor hangs otherwise.

## The boot handshake

`rtkit_boot.rs` follows the order of the Linux `apple_rtkit_wake` and
`apple_rtkit_boot`:

```mermaid
sequenceDiagram
    participant AP as Application processor
    participant IOP as Coprocessor (RTKit)
    AP->>IOP: IOP power INIT (0x220)
    IOP->>AP: HELLO min, max
    AP->>IOP: HELLO reply, the highest version both speak
    IOP->>AP: endpoint map page(s)
    AP->>IOP: each page reply
    AP->>IOP: start crash log, syslog, debug, I/O report, OS log (those announced)
    IOP->>AP: IOP power ON
    AP->>IOP: AP power ON
    IOP->>AP: AP power ON
```

A power report is recorded whenever it comes. An IOP power ON before the
last map page sends AP power ON right after the reply of that page. A second
HELLO, a map page out of turn, or a version neither side speaks is a
`Fault`, and the coprocessor is not used. `running()` holds only once AP
power ON was sent and both power states read ON.

## A session

`Session` runs one coprocessor. `wake` posts IOP power INIT; each `poll`
posts what is held, then reads one message and answers it:

- management goes to the handshake, and its replies are posted;
- a buffer request (crash log, syslog, I/O report, OS log) is answered
  with memory from the `Buffers` of the caller, which maps it through the
  coprocessor IOMMU at the address the coprocessor chose, or anywhere
  when it chose none. The buffer of each endpoint is given once. The crash log
  asking again means the coprocessor crashed, as Linux reads it;
- an I/O report of type 0x8 or 0xc is sent back as it came;
- a syslog entry is handed to the caller and acknowledged on the next
  poll, so the caller may read it before the coprocessor reuses it;
- a message for one of the endpoints of the coprocessor goes to its
  driver, and before the handshake finishes it stops the session.

Messages the FIFO has no room for are held, up to 16, and posted in order.
A session that fails stops and posts nothing more. The buffer of an endpoint
bit is taken with a checked shift, and the endpoints of only RTKit (below
0x20) reach the buffer service.

## A coprocessor memory

`CoprocMemory` (`coproc_memory.rs`) is the `Buffers` a session is given.
The address of the coprocessor is not trusted: one it asks for is used only if
it is 16 KiB aligned, its whole run lies in the window of the coprocessor and
clear of every run already given. Otherwise the run goes at the lowest
free address of the window, never at 0, which RTKit reads as "the
application processor chooses". Sizes round up to 16 KiB, the page of the DART.
Memory comes zeroed from the frame allocator (`coproc_memory_kernel.rs`)
and is mapped in the IOMMU domain the stream of the coprocessor is attached to.
At stop every run is unmapped, then scrubbed and freed. A run whose unmap
fails is kept, and so is one whose map failed partway: its address is
never given again and its memory is freed only once an unmap succeeds.

## What is shown, and what is not

| Property | Shown by |
|---|---|
| Every message built reads back as what it says; any mailbox words parse without a panic | `rtkit_tests.rs`; fuzz target `rtkit_message` |
| The order of the handshake, endpoints started only from the map, running only after both power states read ON | `rtkit_boot_tests.rs`; fuzz target `rtkit_boot` |
| Nothing is written while FULL, nothing read while EMPTY, the second word written last | `asc_mailbox_tests.rs`; fuzz target `asc_mailbox` |
| A session boots in order, gives each buffer once, echoes, acknowledges a syslog entry late, holds and posts in order, and posts nothing once stopped | `rtkit_session_tests.rs`; fuzz target `rtkit_session` |
| The runs of a coprocessor are aligned, inside its window, clear of each other and never at 0; an asked address is used only when it can be; memory goes back only after its unmap, once; a stranded run is kept | `coproc_memory_tests.rs`; fuzz target `coproc_memory` |

Fuzz runs at the commits that added each target, on the build host, with
`cargo fuzz run <target> -- -max_total_time=60` in
`userland/apple_proofs/fuzz`: `rtkit_message` 11.3 million inputs,
`rtkit_boot` 5.8 million, `asc_mailbox` 22.1 million, `rtkit_session`
10 million and `coproc_memory` 0.76 million, none failing. The last found
a stranded run whose address could be given again; it is now kept.

Not yet shown: a coprocessor started on the M5. The tests drive models
built from the Linux source, not the hardware. No driver maps a mailbox yet:
the first stage copies no coprocessor node into the kernel tree until a
driver for it exists. The buffers RTKit asks for go through the
the IOMMU of coprocessor: DART for most ([dart.md](dart.md)), whose grants are
whole 16 KiB pages, and for ANS a SART whose M5 variant has no sourced
layout (release row A-SART).
