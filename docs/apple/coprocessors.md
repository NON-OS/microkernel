# Talking to the coprocessors of the M5: the ASC mailbox and RTKit

This page is for someone changing how NØNOS talks to the M5
coprocessors: ANS for the SSD, DCP for the display, SMC, MTP and the rest.
Each runs the Apple RTKit firmware and exchanges 64-bit messages with the
application processor through an ASC mailbox. The code is in
`src/arch/aarch64/apple/` ([`mod.rs`](../../src/arch/aarch64/apple/mod.rs#L141 "smc_window")); its host tests and fuzz targets are in
`userland/apple_proofs/`.

## The parts

| File | What it does | Meets the machine |
|---|---|---|
| [`asc_mailbox.rs`](../../src/arch/aarch64/apple/asc_mailbox.rs#L77 "Mailbox") | Posts and receives messages through the two FIFOs | no: over the `AscRegs` trait |
| [`asc_window.rs`](../../src/arch/aarch64/apple/asc_window.rs#L28 "AscWindow") | `AscRegs` over a device-memory mapping of the mailbox | yes |
| [`asc_cpu.rs`](../../src/arch/aarch64/apple/asc_cpu.rs#L69 "Cpu") | Starts the CPU of a coprocessor and halts it | no |
| [`asc_cpu_window.rs`](../../src/arch/aarch64/apple/asc_cpu_window.rs#L26 "AscCpuWindow") | Its registers over a device-memory mapping of the ASC window | yes |
| [`rtkit.rs`](../../src/arch/aarch64/apple/rtkit.rs#L102 "mgmt") | Management messages: HELLO, the endpoint map, power states | no |
| [`rtkit_system.rs`](../../src/arch/aarch64/apple/rtkit_system.rs#L71 "system") | Crash log, syslog, I/O report and OS log messages | no |
| [`rtkit_endpoints.rs`](../../src/arch/aarch64/apple/rtkit_endpoints.rs#L23 "Endpoints") | The set of endpoints a coprocessor announces | no |
| [`rtkit_boot.rs`](../../src/arch/aarch64/apple/rtkit_boot.rs#L81 "step"), `rtkit_out.rs` | The boot handshake as a state machine | no |
| [`rtkit_session.rs`](../../src/arch/aarch64/apple/rtkit_session.rs#L31 "Session"), `rtkit_session_system.rs`, `rtkit_session_types.rs` | One coprocessor from wake on: the handshake over the mailbox and the endpoints of RTKit served | no |
| [`coproc_memory.rs`](../../src/arch/aarch64/apple/coproc_memory.rs#L33 "CoprocMemory"), `coproc_memory_types.rs` | The memory RTKit asks for and the files a driver lends, placed and taken back | no |
| [`coproc_memory_kernel.rs`](../../src/arch/aarch64/apple/coproc_memory_kernel.rs#L32 "DomainSpace") | That memory in an IOMMU domain, from the frame allocator | yes |

Every file but `asc_window.rs`, `asc_cpu_window.rs` and `coproc_memory_kernel.rs` only
computes, and is tested and fuzzed on the host.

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
| Every message built reads back as what it says; any mailbox words parse without a panic | [`rtkit_tests.rs:41`](../../userland/apple_proofs/src/rtkit_tests.rs#L41 "the_management_messages_this_side_sends_carry_what_they_say"); fuzz target [`rtkit_message`](../../userland/apple_proofs/fuzz/fuzz_targets/rtkit_message.rs#L32 "fuzz_target") |
| The order of the handshake, endpoints started only from the map, running only after both power states read ON | [`rtkit_boot_tests.rs:23`](../../userland/apple_proofs/src/rtkit_boot_tests.rs#L23 "a_whole_boot_sends_each_message_in_linuxs_order"); fuzz target [`rtkit_boot`](../../userland/apple_proofs/fuzz/fuzz_targets/rtkit_boot.rs#L30 "fuzz_target") |
| Nothing is written while FULL, nothing read while EMPTY, the second word written last | [`asc_mailbox_tests.rs:71`](../../userland/apple_proofs/src/asc_mailbox_tests.rs#L71 "a_message_is_posted_by_its_second_word_after_the_barrier"); fuzz target [`asc_mailbox`](../../userland/apple_proofs/fuzz/fuzz_targets/asc_mailbox.rs#L81 "fuzz_target") |
| A session boots in order, gives each buffer once, echoes, acknowledges a syslog entry late, holds and posts in order, and posts nothing once stopped | [`rtkit_session_tests.rs:50`](../../userland/apple_proofs/src/rtkit_session_tests.rs#L50 "a_session_boots_and_hands_up_only_its_drivers_messages"); fuzz target [`rtkit_session`](../../userland/apple_proofs/fuzz/fuzz_targets/rtkit_session.rs#L64 "fuzz_target") |
| The runs of a coprocessor are aligned, inside its window, clear of each other and never at 0; an asked address is used only when it can be; memory goes back only after its unmap, once; a stranded run is kept; a file lent is written whole before it is mapped | [`coproc_memory_tests.rs:82`](../../userland/apple_proofs/src/coproc_memory_tests.rs#L82 "an_asked_address_is_used_only_when_aligned_inside_and_clear"); fuzz target [`coproc_memory`](../../userland/apple_proofs/fuzz/fuzz_targets/coproc_memory.rs#L65 "fuzz_target") |
| A halted CPU is started after the barrier, its hello waited for in silence, and it is halted before the first run is unmapped; one found running is woken and left running | [`asc_cpu_tests.rs:117`](../../userland/apple_proofs/src/asc_cpu_tests.rs#L117 "a_halted_cpu_is_started_and_its_hello_waited_for_in_silence") |

Fuzz runs at the commits that added each target, on the build host, with
`cargo fuzz run <target> -- -max_total_time=60` in
`userland/apple_proofs/fuzz`: `rtkit_message` 11.3 million inputs,
`rtkit_boot` 5.8 million, `asc_mailbox` 22.1 million, `rtkit_session`
10 million and `coproc_memory` 0.76 million, none failing. The last found
a stranded run whose address could be given again; it is now kept
([`coproc_memory.rs:40`](../../src/arch/aarch64/apple/coproc_memory.rs#L40 "stranded")).

Not yet shown: a coprocessor started on the M5. The tests drive models
built from the Linux source, not the hardware. Two drivers map a mailbox:
the SMC session, or in its place the probe built with `nonos-apple-smc-probe`
([`smc_window.rs:61`](../../src/arch/aarch64/apple/smc_window.rs#L61 "mailbox")), and the MTP driver
([`mtp/windows.rs:44`](../../src/arch/aarch64/apple/mtp/windows.rs#L44 "AscWindow")). The first stage writes only those coprocessor nodes
into the kernel tree: the SMC ([`kernel_tree_smc.rs:17`](../../nonos-apple-stage1/src/kernel_tree_smc.rs#L17 "SMC")) and the MTP
mailbox ([`kernel_tree_mtp.rs:17`](../../nonos-apple-stage1/src/kernel_tree_mtp.rs#L17 "MTP")). The buffers RTKit asks for go
through the IOMMU of the coprocessor: DART for most ([dart.md](dart.md)), whose grants are
whole 16 KiB pages, and for ANS a SART whose M5 variant has no sourced
layout (release row A-SART). The SMC has no IOMMU, so it is given no memory: only
a buffer at an address of its own, outside the RAM, is agreed to
([`give`](../../src/arch/aarch64/apple/smc_own_memory.rs#L56 "give")).

## Parts

- [The ASC mailbox and the RTKit messages](coprocessors-mailbox.md)
- [The boot handshake, a session and coprocessor memory](coprocessors-session.md)
- [The internal SSD: the ANS controller](ans.md)
