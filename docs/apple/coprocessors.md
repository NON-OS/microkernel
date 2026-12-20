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
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    boot[rtkit_boot: handshake] -->|Message to send| mbox[asc_mailbox]
    mbox -->|send0, send1| win[asc_window: device memory]
    win -->|recv0, recv1| mbox
    mbox -->|Received| parse[rtkit, rtkit_system: parse]
    parse -->|Mgmt| boot
    parse -->|System: buffer, syslog, echo| driver[coprocessor driver]
```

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

## Parts

- [The ASC mailbox and the RTKit messages](coprocessors-mailbox.md)
- [The boot handshake, a session and coprocessor memory](coprocessors-session.md)
