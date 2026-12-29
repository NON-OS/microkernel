# Kernel logging

Where the NONOS kernel writes its messages, the tags they start with, and how to read them on a machine with or without a serial port.

## Where messages go

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    K[kernel code] --> S[serial console]
    B[boot_log] --> S
    B --> P[panel]
    C[capsule with Debug] -->|MkDebug| S
    S --> T[serial tail]
    T -->|MkLogTail| L[Terminal log]
```

The [serial console](../overview/glossary-rollback-index.md#serial-console) is the main record. Kernel code writes `[TAG]` lines to it, the `boot_log` helpers write the same lines there and, when the on-screen log is built in, to the panel, and a [capsule](../overview/glossary-boot-root-record.md#capsule) with the `Debug` [capability](../overview/glossary-boot-root-record.md#capability) can add its own. On images built with `nonos-log-tail`, which the `standard` [build profile](../overview/glossary-boot-root-record.md#build-profile) keeps, or with `capsule-serial-debug`, which only development images keep, the kernel also keeps a copy in memory, the serial tail, which the Terminal command `log` reads back. On a standard image the console carries only the lines of the kernel itself: no capsule may write to it there, so the tail holds no output of any app.

### The serial console

On x86_64 the console is the 16550 UART at I/O port `0x3F8`, which `init` sets to 115200 baud, 8 data bits, no parity, one stop bit ([`src/arch/x86_64/console.rs:32-60`](../../src/arch/x86_64/console.rs#L32-L60 "TX_RETRIES")). `init` first writes a pattern to the scratch register and reads it back. With no UART there, output is dropped and the boot goes on. A byte waits at most `TX_RETRIES`, 10 000 polls, for the transmitter, so a stuck port cannot hang the kernel.

### The serial tail

Every byte the console takes is also kept in memory: the first `HEAD`, 64 KiB, of the boot, which is never pushed out, and the latest `CAPACITY`, 64 KiB ([`src/sys/serial/tail.rs:27-32`](../../src/sys/serial/tail.rs#L27-L32 "CAPACITY")). `write_byte` keeps the byte before it tries the UART, so the tail fills on a machine with no serial port too ([`src/sys/serial/core.rs:73-76`](../../src/sys/serial/core.rs#L73-L76 "write_byte")). A byte that arrives while the tail is being read is dropped from the tail, not waited for.

The tail exists only in kernels built with `nonos-log-tail` or `capsule-serial-debug`: without either, `keep` returns at once and nothing is kept (`src/sys/serial/tail.rs`, `keep`). The `standard` build profile keeps `nonos-log-tail`. The `hardened` and `airgapped` build profiles drop it through `debugFeatures` ([`tools/nix/config.nix:76`](../../tools/nix/config.nix#L76 "debugFeatures"), [`tools/nix/config.nix:91`](../../tools/nix/config.nix#L91 "sharedGroupFeatures"), [`tools/nix/config.nix:76`](../../tools/nix/config.nix#L76 "debugFeatures")), so on those images the kernel lines stay on the serial port only. These are build profiles, chosen when the image is made. The Hardened and Air-Gapped [boot profiles](../overview/glossary-amnesic-boot.md#boot-profile) in the boot menu do not change what a kernel was built with.

### The panel

The kernel on-screen boot log is off. `init_after_fb` prints `[fbconsole] on-screen log disabled; serial only` unless the kernel was built with `NONOS_FBCONSOLE=1` ([`src/sys/boot_log/init.rs:33-50`](../../src/sys/boot_log/init.rs#L33-L50 "init_after_fb")). In such a build the log leaves the panel at the first frame of userspace; from then on only a `[FATAL]` line is drawn ([`src/sys/boot_log/owner.rs`](../../src/sys/boot_log/owner.rs)). The panel is still used when the [boot stops](../overview/glossary-amnesic-boot.md#boot-stop) or the kernel panics; see [panic and boot stop](panic-and-boot-stop.md).

### Capsule lines

A capsule holding the `Debug` capability writes one line of up to `MAX_LEN`, 256 bytes, with `MkDebug` ([`src/syscall/microkernel/debug.rs:39-71`](../../src/syscall/microkernel/debug.rs#L39-L71 "MAX_LEN")). Its number is the tag `SYS_MK_DEBUG`, `0x4742444D` ([`src/syscall/microkernel/numbers/hardware.rs:67`](../../src/syscall/microkernel/numbers/hardware.rs#L67 "SYS_HV_RECV")). A spawn grants it only in a kernel built with `capsule-serial-debug`; otherwise `serial_debug_cap` returns 0 ([`src/capabilities/serial_debug.rs:29-45`](../../src/capabilities/serial_debug.rs#L29-L45 "serial_debug_cap")). The run of a Terminal of a Linux program keeps its output to itself: `sys_mk_debug` sends its lines only to the inbox of that process and never to the console ([`src/syscall/microkernel/debug.rs:41-68`](../../src/syscall/microkernel/debug.rs#L41-L68 "sys_mk_debug")).

### The structured log and the debug ring

Two more facilities exist and are not active on a normal image:

- The `log_info!`, `log_warn!` and related macros format a message and pass it to `log::log` ([`src/log/manager/state.rs:32-91`](../../src/log/manager/state.rs#L32-L91 "LogManager")). A `LogManager` is installed when the kernel image is loaded (`LOGGER`, [`src/log/manager/state.rs:30`](../../src/log/manager/state.rs#L30 "LOGGER")) and keeps the last `RAM_BUF_SIZE`, 1024, entries with a SHA3 hash chain ([`src/log/backend/ram_buffer.rs:20`](../../src/log/backend/ram_buffer.rs#L20 "RAM_BUF_SIZE")); `log::init` runs once the heap is up ([`src/log/backend/ram_buffer.rs:20`](../../src/log/backend/ram_buffer.rs#L20 "RAM_BUF_SIZE")), and adds a serial echo only on attack-suite and serial-debug images ([`src/log/manager/lifecycle.rs:30-36`](../../src/log/manager/lifecycle.rs#L30-L36 "LOGGER")). So on every build these messages fill the RAM ring, and reach the console only on those images (NKA-2026-044).
- With the `dbg-ring` feature, `RING_LEN`, 4096, fixed 32-byte records go to a ring in the `.nonos.dbg_ring` section, and the panic handler drains them to the console ([`src/log/dbg_ring/types.rs:22-34`](../../src/log/dbg_ring/types.rs#L22-L34 "RING_LEN"), [`src/log/dbg_ring/drain.rs:26-41`](../../src/log/dbg_ring/drain.rs#L26-L41 "RING_LEN")). Without the feature, every ring call compiles to nothing.

## Reading the log on a running system

The Terminal command `log` reads the serial tail:

```sh
log
log rtl tpm
log > boot.txt
```

Not tested in this release.

`log` alone shows the newest `NEWEST`, 200, lines. With words, `run` shows every line that contains any of them, ignoring case ([`userland/capsule_terminal/src/command/builtin/log_lines.rs:27-53`](../../userland/capsule_terminal/src/command/builtin/log_lines.rs#L27-L53 "NEWEST")). `log > boot.txt` writes the output to a file, as with any command. On an image without the tail it prints `log: no line matches`.

The command calls `mk_log_tail`, the `MkLogTail` system call, number `0x474F4C4D`, which the kernel names `SYS_LOG_TAIL` ([`src/syscall/microkernel/numbers/data.rs:51-52`](../../src/syscall/microkernel/numbers/data.rs#L51-L52 "SYS_DATA_FEED_BEGIN")). It needs the `AttestRead` [capability](capabilities.md), checked as `can_attest_read` ([`src/syscall/caps/checks/system.rs:56`](../../src/syscall/caps/checks/system.rs#L56 "can_attest_read")). The Terminal requests it in `CAPSULE_REQUIRED_CAPS` ([`userland/capsule_terminal/Capsule.mk:24-29`](../../userland/capsule_terminal/Capsule.mk#L24-L29 "CAPSULE_REQUIRED_CAPS")), where it is the `ATTEST_READ` bit ([`abi/caps.toml:37`](../../abi/caps.toml#L37 "ATTEST_READ")). `sys_log_tail` copies up to `KEPT` bytes, oldest first ([`src/syscall/microkernel/log_tail.rs:32-46`](../../src/syscall/microkernel/log_tail.rs#L32-L46 "sys_log_tail")). The Terminal itself is described on [Terminal](../using/terminal.md).

## Reading the log with a serial port or in QEMU

On a machine with a COM1 port, a serial terminal set to 115200 8N1 receives the console from the first kernel line on; that follows from the UART setup above and was not tested on hardware in this release. Under QEMU, the build has targets that write it to a file:

```sh
make nonos-mk-run-serial-log
make nonos-mk-run-smp-serial-log
```

Not tested in this release.

The first, `nonos-mk-run-serial-log`, boots the desktop image on one CPU and writes the console to `QEMU_SERIAL_LOG`, `target/qemu-serial.log` ([`mk/40-boot-qemu.mk:116-126`](../../mk/40-boot-qemu.mk#L116-L126 "QEMU_SERIAL_LOG"), [`mk/10-qemu.mk:45`](../../mk/10-qemu.mk#L45 "QEMU_SERIAL_LOG")). The second, `nonos-mk-run-smp-serial-log`, boots on `QEMU_SMP`, 4, CPUs and writes `QEMU_SMP_SERIAL_LOG`, `target/qemu-smp-serial.log` ([`mk/40-boot-verify.mk:85-95`](../../mk/40-boot-verify.mk#L85-L95 "QEMU_SMP_SERIAL_LOG"), [`mk/10-qemu.mk:46-55`](../../mk/10-qemu.mk#L46-L55 "QEMU_SMP_SERIAL_LOG")). See [make targets](../build/make-targets.md).

## Tags

Each kernel line starts with a tag in square brackets. These are the ones a reader meets most:

| Tag | Written by | Meaning |
|---|---|---|
| `[NONOS]`, `[UKERNEL]`, `[INIT]` | `kernel_entry` and the `boot_log` helpers | boot milestones |
| `[FATAL]` | `stop` ([`src/boot/stop.rs:28-35`](../../src/boot/stop.rs#L28-L35 "stop")) | a boot step failed and the boot stopped |
| `[ERROR]`, `[WARN]` | `error` and `warn` in `boot_log` ([`src/sys/boot_log/output.rs:88-96`](../../src/sys/boot_log/output.rs#L88-L96 "error")) | something failed or fell short; a stage of kernel init prints `[ERROR]` just before it stops the boot |
| `[CRYPTO-POST]` | `run_selftest` | the known-answer tests of SHA3-256, BLAKE3, ChaCha20-Poly1305 and Ed25519; a failure names the primitive and the boot goes on |
| `[TRAP xx]`, `[PANIC xx]` | `dump_trap`, `emit_fatal_notice` | a CPU exception; `xx` is its short name, such as `PF`. `[TRAP xx]` is printed for `PF`, `GP` and `UD` only |
| `[SMP]`, `[SMP-PROOF]` | CPU bring-up | CPUs found, started and online |
| `[CPU-PROT]` | `report` | SMEP, SMAP, UMIP, NX and write protect as read back |
| `[MEM]`, `[VM-INIT]`, `[KSEC]`, `[STACK-GUARD]` | memory init | the physical span, page tables, W^X and stack guards |
| `[TIMER]`, `[APIC]`, `[BOOT-ENTROPY]` | clock and tick setup | the counter rate, the tick, the boot nonce |
| `[HEAP-GUARD]`, `[OOM]` | the kernel heap | a corrupted block, or an exhausted heap |
| `[EXIT]` | `note` ([`src/process/exit/end_note.rs:23-37`](../../src/process/exit/end_note.rs#L23-L37 "note")) | a [driver capsule](../overview/glossary-dma-pool.md#driver-capsule) ended by itself with a nonzero status |

`[TRAP xx]` and `[PANIC xx]` are explained on [panic and boot stop](panic-and-boot-stop.md); memory lines on [memory and paging](memory-and-paging.md); CPU lines on [scheduler and SMP](scheduler-and-smp.md).

## What is never written

- The bootloader random seed. `log_entropy` says only whether it arrived ([`src/entry/security.rs:45-48`](../../src/entry/security.rs#L45-L48 "log_entropy")).
- The output of a Linux run in the Terminal, as above.

Fault lines do print addresses: the `[TRAP xx]` line from `dump_trap` carries the instruction and stack pointers, CR3 and, for a page fault, the faulting address ([`src/arch/x86_64/diag/dump_trap.rs:28-65`](../../src/arch/x86_64/diag/dump_trap.rs#L28-L65 "dump_trap")). A trap from user mode, and the page walk under it, go to the console alone through `end_fatal_unkept`, never into the serial tail `MkLogTail` hands back ([`src/sys/serial/core.rs:149`](../../src/sys/serial/core.rs#L149 "write_fatal_line_unkept")); the tail keeps the logger's line for the fault, whose addresses a production build redacts. At shutdown the [ZeroState](../overview/glossary-stark-proof.md#zerostate) wipe clears the ring of the structured log (`wipe_ram_log`) and then the serial tail (`tail::wipe`), both statics outside the heap. The lock of a CPU that has halted is taken from it, and no lock is waited for, since its holder may be the CPU shutting down; a buffer whose lock was held keeps its bytes until power goes, and the wipe prints `[ZS] kernel log not wiped` or `[ZS] serial tail not wiped` when that happens (`src/security/hardening/memory_sanitization/wipe_order.rs`, NKA-2026-044). The panic wipe clears both the same way before it powers off (`src/security/zerostate/panic_wipe.rs`).

## Limits

- The structured log fills a 1024-entry RAM ring on every build and reaches the console only on attack-suite and serial-debug images.
- The serial tail exists only on images built with `nonos-log-tail` or `capsule-serial-debug`. The `hardened` and `airgapped` build profiles drop both (`tools/nix/config.nix`), so they keep no tail and `log` has nothing to show there.
- The tail keeps 128 KiB: the start of the boot and the latest lines. The middle of a long run is lost.
- The on-screen boot log is a build-time choice.

## See also

- [Panic and boot stop](panic-and-boot-stop.md)
- [Boot handoff](boot-handoff.md)
- [Terminal](../using/terminal.md)
- [Troubleshooting](../install/troubleshooting.md)
- [Report a machine](../hardware/report.md)
- [Profiles](../build/profiles.md)
- [Kernel entry helpers and module roots](kernel-entry-module-roots.md): the `log` compatibility paths
