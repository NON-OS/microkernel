# Panic and boot stop

What the NONOS kernel does when it cannot go on, what the panel and the [serial console](../overview/glossary-rollback-index.md#serial-console) show in each case, and what a person can do next.

## At a glance

| Event | Panel | Serial console | Other CPUs |
|---|---|---|---|
| A boot step fails | notice band `NONOS BOOT STOPPED`, for most steps | `[FATAL]` line | not started yet, or idle |
| Install asked, no installer | notice band | `[ERROR]` line | keep idling |
| Bootloader not admitted | notice band | `[ERROR]` line | keep idling |
| Handoff refused | breadcrumb strip, VGA text | `[NONOS] Handoff FAIL` | not started yet |
| Kernel panic | red band `KERNEL PANIC` | panic message, then a `[ZEROSTATE]` line | stopped by NMI; wiped, off |
| Kernel CPU exception | nothing new | `[PANIC xx]`, after `[TRAP xx]` for some, then `[ZEROSTATE]` lines | stopped by NMI; wiped, off |
| Fault in a [capsule](../overview/glossary-boot-root-record.md#capsule) | nothing | `[TRAP xx]` for `PF`, `GP`, `UD` | unaffected; the capsule ends |
| Kernel heap exhausted | nothing new | `[OOM]` lines, then `[ZEROSTATE]` lines | stopped by NMI; wiped, off |
| [TLB shootdown](../overview/glossary-stark-proof.md#tlb-shootdown) timeout | nothing new | `[FATAL]` line, then `[ZEROSTATE]` lines | stopped by NMI; wiped, off |

A boot stop, an install or loader refusal and a refused handoff end in a loop that masks interrupts and halts the CPU, as `halt` does ([`src/arch/x86_64/abi.rs:30-36`](../../src/arch/x86_64/abi.rs#L30-L36 "halt")): no session has started, so nothing is held to wipe. A panic, a kernel CPU exception, an exhausted heap and a shootdown timeout come mid-session, and each leaves through the panic path, which wipes the heap and powers off (below). NONOS does not restart the machine on its own. The kernel has no driver for a chipset watchdog, so nothing arms, feeds or stops one. Whether firmware ever leaves one running was not tested in this release.

## What to do after a stop

- Read the band. A boot stop names the step that failed, and the step names the subsystem. A panic names the source file and line.
- If the machine has a serial port, the console has the full sequence before the stop. On a running Standard image the Terminal command `log` shows the same lines; after a stop the Terminal is not running.
- Try another [boot mode](../install/boot-modes.md). Safe Mode starts no network, no audio driver and no optional app.
- Report the machine with the step text; see [report a machine](../hardware/report.md) and [troubleshooting](../install/troubleshooting.md).

## A boot step fails

A [boot stop](../overview/glossary-amnesic-boot.md#boot-stop) goes through `stop` ([`src/boot/stop.rs:25-41`](../../src/boot/stop.rs#L25-L41 "TITLE")). It prints `[FATAL] <step>: <detail>` on the serial console, draws a notice band titled `NONOS BOOT STOPPED` with the step, the detail and a hint line pointing to the serial log, and halts. Stages of kernel init call it through `fatal`, which first prints the step as an `[ERROR]` line ([`src/kernel_core/init/entry/fatal.rs:22-25`](../../src/kernel_core/init/entry/fatal.rs#L22-L25 "fatal")).

These are the steps that stop the boot this way, with the step text the `[FATAL]` line and the band show:

| Step text | Where |
|---|---|
| `arch GDT init failed` | `init_cpu_tables` ([`src/boot/main/core_init/cpu_tables.rs:26`](../../src/boot/main/core_init/cpu_tables.rs#L26 "init_cpu_tables")) |
| `arch syscall init failed` | `syscall::init` in `init_cpu_tables` ([`src/boot/main/core_init/cpu_tables.rs:26`](../../src/boot/main/core_init/cpu_tables.rs#L26 "init_cpu_tables")) |
| `preemption timer install failed` | `install_on_bsp` ([`src/arch/x86_64/interrupt/apic/preemption/install.rs:34`](../../src/arch/x86_64/interrupt/apic/preemption/install.rs#L34 "install_on_bsp")) |
| `security: speculation mitigations failed` | `speculation::init` ([`src/arch/x86_64/interrupt/apic/preemption/install.rs:34`](../../src/arch/x86_64/interrupt/apic/preemption/install.rs#L34 "install_on_bsp")); `init` returns `Ok` on every path, so this stop never happens in this release ([`src/arch/x86_64/interrupt/apic/preemption/install.rs:34-50`](../../src/arch/x86_64/interrupt/apic/preemption/install.rs#L34-L50 "install_on_bsp"), [`src/security/hardening/spectre_mitigations/init.rs:27-37`](../../src/security/hardening/spectre_mitigations/init.rs#L27-L37 "init")) |
| `crypto: init_rng failed` | `init_rng` ([`src/crypto/util/rng/global/init.rs:39`](../../src/crypto/util/rng/global/init.rs#L39 "init_rng")) |
| `ipc: init_ipc_secret failed` | `init_ipc_secret` ([`src/ipc/nonos_channel/hash.rs:27`](../../src/ipc/nonos_channel/hash.rs#L27 "init_ipc_secret")) |
| `smp: init_bsp failed` | `init_bsp` ([`src/ipc/nonos_channel/hash.rs:27`](../../src/ipc/nonos_channel/hash.rs#L27 "init_ipc_secret")) |
| `memory: init_unified_vm failed` | `init_unified_vm` ([`src/kernel_core/init/entry/init_vm_and_protection.rs:27`](../../src/kernel_core/init/entry/init_vm_and_protection.rs#L27 "init_unified_vm")) |
| `memory: init_mmu failed` | `init_mmu`, a CPU without NX ([`src/kernel_core/init/entry/init_vm_and_protection.rs:40`](../../src/kernel_core/init/entry/init_vm_and_protection.rs#L40 "init_mmu")) |
| `memory: protection flags unreadable` | `protection_flags` ([`src/memory/mmu/mmu/api.rs:54`](../../src/memory/mmu/mmu/api.rs#L54 "protection_flags")) |
| `cpu: SSE bring-up failed` | `enable_sse_avx` ([`src/arch/x86_64/boot/validation/sse_avx.rs:74`](../../src/arch/x86_64/boot/validation/sse_avx.rs#L74 "enable_sse_avx")) |
| `Init process creation failed` | `boot::stop` after `create_process` ([`src/process/core/table/create.rs:34`](../../src/process/core/table/create.rs#L34 "create_process")) |
| `Init address space creation failed` | `create_address_space` ([`src/process/core/table/create.rs:34`](../../src/process/core/table/create.rs#L34 "create_process")) |
| `Init kernel stack allocation failed` | `allocate_kernel_stack` ([`src/kernel_core/process_spawn/kernel_stack.rs:68`](../../src/kernel_core/process_spawn/kernel_stack.rs#L68 "allocate_kernel_stack")) |

Three of these show no band. `memory: init_mmu failed`, `memory: protection flags unreadable` and `cpu: SSE bring-up failed` happen after the low identity map is gone and before the kernel maps the framebuffer, so they reach the serial console only; see the next section.

One more step stops without a band. If the hardware reports memory encryption and turning it on fails, `init_memory_encryption` prints `[FATAL] memory encryption: hardware fault during enable` and halts, rather than run in plaintext on a machine that claims otherwise ([`src/boot/main/init_memory_encryption.rs:25-53`](../../src/boot/main/init_memory_encryption.rs#L25-L53 "init_memory_encryption")).

`stop` halts only the CPU that calls it. The last three steps run after the other CPUs have started; they stay in their idle loops with nothing to run.

## Which screen the band is drawn on

`screen` picks the framebuffer: the mapping of the kernel itself once `init_arch_framebuffer` has made it, and before that the loader identity mapping of the firmware framebuffer, while that mapping still exists ([`src/sys/boot_log/screen.rs:28-33`](../../src/sys/boot_log/screen.rs#L28-L33 "screen")). `show_notice` then fills a band across the top and writes the lines, without allocating and without taking a lock ([`src/sys/boot_log/notice_screen.rs:35-48`](../../src/sys/boot_log/notice_screen.rs#L35-L48 "show_notice")).

Two cases show nothing on the panel. A stop between the removal of the low identity map in `init_vm_and_protection` and the framebuffer mapping later in kernel init has no framebuffer it may write to. A machine whose loader passed no framebuffer has none at all. In both cases the serial console is the only record; see [logging](logging.md).

## The three refusals before init

`microkernel_main` checks three things before it creates the first process. Nothing has been started yet, so there is nothing to undo.

If the person chose to install from the boot menu and the image was built without first-boot setup or without the installer capsule, `HAS_INSTALLER` is false ([`src/kernel_core/init/entry/install_refusal.rs:28-29`](../../src/kernel_core/init/entry/install_refusal.rs#L28-L29 "HAS_INSTALLER")). `refuse_install_without_installer` then shows `Install NONOS: this image has no installer`, says that nothing was written to any disk and that the person should restart and choose another entry, and halts ([`src/kernel_core/init/entry/install_refusal.rs:38-51`](../../src/kernel_core/init/entry/install_refusal.rs#L38-L51 "refuse_install_without_installer")).

If the check of the kernel itself of the bootloader refused it, or the boot carried no [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record) or loader [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) to check, `refuse_unchecked_loader` shows `The bootloader failed the kernel check` or `The bootloader could not be checked`, says that no program was started, and halts ([`src/kernel_core/init/entry/loader_refusal.rs:34-55`](../../src/kernel_core/init/entry/loader_refusal.rs#L34-L55 "refuse_unchecked_loader")). How that check works is on [boot chain and signatures](../security/boot-chain-and-signatures.md).

A release kernel (`nonos-release`) also needs the word of its loader that the [STARK proof](../overview/glossary-stark-proof.md#stark-proof) of the kernel held (`zk.proof`, [boot handoff](boot-handoff-structure.md)). Without it `refuse_unproven_kernel` shows `The STARK proof of this kernel was not checked`, says that no program was started, and halts (`src/kernel_core/init/entry/loader_refusal.rs`). That finds a development or an older loader in front of a release. It cannot find a loader that lies about what it checked; the check of the loader itself, just above, is for that. Any other kernel goes on and shows `path only`. The first stage on Apple silicon does not write `zk` yet, so a kernel it starts could not be built with `nonos-release`; no profile does.

A refused handoff stops even earlier, before the kernel trusts any framebuffer. That case is on [boot handoff](boot-handoff.md).

## Kernel panic

A Rust panic in the kernel runs `panic` ([`src/boot/panic/handler.rs:61-75`](../../src/boot/panic/handler.rs#L61-L75 "panic")), which hands everything to `end` ([`src/boot/panic/end.rs:18-33`](../../src/boot/panic/end.rs#L18-L33 "panic")):

1. `end` takes the panic path with one compare-and-swap on a word that holds the stage and the CPU that took it ([`src/boot/panic/stage.rs:53-59`](../../src/boot/panic/stage.rs#L53-L59 "next")). Only that CPU prints and paints.
2. It prints `!!! KERNEL PANIC !!!` and the panic message, with its source location, on the serial console, and drains the debug ring there on kernels built with that feature.
3. `show` paints a red band across the top of the framebuffer with `KERNEL PANIC`, the source file and line, and `details on the serial console` ([`src/sys/boot_log/panic_screen.rs:26-48`](../../src/sys/boot_log/panic_screen.rs#L26-L48 "BAND_HEIGHT")). Nothing is written to VGA text memory: 0xB8000 is in the address space of no process, and the write once faulted a panic raised in one.
4. `send_panic_ipi` stops every other CPU with an NMI, which arrives even at a CPU that spins with interrupts masked ([`src/smp/panic_ipi.rs:31-36`](../../src/smp/panic_ipi.rs#L31-L36 "send_panic_ipi")). In `on_nmi` each one marks itself halted and stops ([`src/smp/nmi/handle.rs:32-48`](../../src/smp/nmi/handle.rs#L32-L48 "on_nmi")).
5. It prints `[ZEROSTATE] panic: cpus halted, wiping, powering off`, or `a cpu did not halt` in place of `cpus halted`, without the console lock, marks the wipe begun, then wipes the heap and powers off (`zerostate::panic_wipe_and_off`, [`src/boot/panic/end.rs:86-93`](../../src/boot/panic/end.rs#L86-L93 "panic_wipe_and_off")).

A fault or a second panic raised by the CPU that took the path, before its wipe began, goes straight to step 4. Any other CPU that enters parks for the NMI, and so does any entry after the wipe began.

A power-off or reboot asked for after the panic path was taken parks too: `terminate` reads the panic stage before its own once-guard, so it never starts flushing disks and calling capsules while the panic path stops the CPUs (`src/security/zerostate/terminate.rs`). The other way round, a fault during the leave or wipe of a normal power-off escalates to the panic path, which wipes the heap and powers off: the power-off ends, wiped, without finishing its own wipe of process memory. A double fault runs on the 16 KiB IST stack of a CPU, in the `.bss` of the kernel image; the wipe keeps `sp` ± 64 KiB and the whole image, so it never reaches the stack it runs on (`src/security/zerostate/panic_stack.rs`).

## CPU exceptions

A page fault, a general protection fault and an invalid opcode first print a `[TRAP xx]` line through `dump_trap`, with the privilege level, the instruction and stack pointers, the code and stack segments, flags, CR3, the address-space id, the pid, the error code and, for a page fault, CR2 ([`src/arch/x86_64/diag/dump_trap.rs:28-65`](../../src/arch/x86_64/diag/dump_trap.rs#L28-L65 "dump_trap")). `xx` is the short name of the exception: `PF`, `GP` or `UD`. Other exceptions print no `[TRAP xx]` line. A page fault prints its line before the kernel tries to resolve it, so a fault the kernel then resolves leaves a line too, and a fault from user mode adds the page-table walk to the address through `print_walk` ([`src/arch/x86_64/diag/walk_fault.rs:28-30`](../../src/arch/x86_64/diag/walk_fault.rs#L28-L30 "print_walk")). Both lines of a user-mode trap go to the console alone, not into the serial tail a capsule can read ([logging](logging.md)).

The page-fault `handle` first tries to resolve the fault, such as a page mapped on demand or a copy-on-write page ([`src/interrupts/handlers/exceptions/page_fault.rs:30-52`](../../src/interrupts/handlers/exceptions/page_fault.rs#L30-L52 "handle")). If it cannot:

- In user mode, `terminate_user_process` ends the capsule with exit status -11 ([`src/interrupts/handlers/exceptions/page_fault.rs:78-84`](../../src/interrupts/handlers/exceptions/page_fault.rs#L78-L84 "terminate_user_process")). The rest of the system keeps running. Other exceptions in user mode end the capsule the same way with their own status, such as -4 for an invalid opcode, passed to `exit_and_yield` ([`src/interrupts/handlers/exceptions/opcode.rs:82`](../../src/interrupts/handlers/exceptions/opcode.rs#L82 "terminate_user_process")).
- In kernel mode, `kernel_panic` prints `[PANIC PF] fatal kernel fault, no recovery path rip=` with the instruction address and `-- to the panic path: wipe, power off`, through `emit_fatal_notice` ([`src/arch/x86_64/diag/fatal_notice.rs:23-29`](../../src/arch/x86_64/diag/fatal_notice.rs#L23-L29 "fatal")), and leaves through `fatal` ([`src/interrupts/handlers/exceptions/page_fault.rs:78-94`](../../src/interrupts/handlers/exceptions/page_fault.rs#L78-L94 "terminate_user_process"), [`src/boot/panic/end.rs:58-60`](../../src/boot/panic/end.rs#L58-L60 "fatal")): it prints `[ZEROSTATE] fatal kernel fault`, then steps 4 and 5 of a panic. The kernel branch of every exception ends the same way, the double fault and the machine check included.

A kernel general protection fault prints its own `[PANIC GP]` line with the selector from the error code, through a local `emit_fatal_notice` ([`src/interrupts/handlers/exceptions/gpf.rs:73-84`](../../src/interrupts/handlers/exceptions/gpf.rs#L73-L84 "emit_fatal_notice")). A double fault uses `emit_fatal_notice_nolock`, which writes without taking the console lock, since the interrupted code may hold it ([`src/arch/x86_64/diag/fatal_notice.rs:30`](../../src/arch/x86_64/diag/fatal_notice.rs#L30 "emit_fatal_notice_nolock")).

This path paints nothing on the panel, so on a machine without a serial port the machine simply powers off.

## Kernel heap exhausted

When the kernel heap cannot satisfy an allocation, `alloc_error_handler` calls `handle_oom` ([`src/lib.rs:77-81`](../../src/lib.rs#L77-L81 "handle_oom")). `handle_oom` prints `[OOM] ALLOCATION FAILED` with the requested size and alignment, dumps the memory-map and surface accounting, prints `[OOM] to the panic path: wipe, power off` and leaves through `fatal`, as a kernel fault does ([`src/entry/oom.rs:33-42`](../../src/entry/oom.rs#L33-L42 "fatal")). The module forbids allocation on this path, which is why `handle_oom` prints the size through the `print_dec` of the console itself and not the formatter. The heap is the 64 MiB described on [memory and paging](memory-and-paging.md).

## TLB shootdown timeout

When a CPU changes a page table and another CPU has not acknowledged the flush after `SHOOTDOWN_TIMEOUT_MS`, `fail_timed_out` prints `[FATAL] TLB shootdown timeout outstanding=n ms=2000`, which on a machine without an NMI, as aarch64, also names the CPU that asked and those that have not answered, `asked by cpu=0 owing cpu=3` ([`src/memory/paging/manager/shootdown/owing.rs:24`](../../src/memory/paging/manager/shootdown/owing.rs#L24 "say")), reports where each CPU last was, and leaves through `fatal`, which stops the other CPUs, wipes and powers off ([`src/memory/paging/manager/shootdown/slow.rs:61-62`](../../src/memory/paging/manager/shootdown/slow.rs#L61-L62 "fatal")). A stale translation could reach memory that was freed, so the kernel does not continue. See [scheduler and SMP](scheduler-and-smp.md).

## See also

- [Boot handoff](boot-handoff.md)
- [Logging](logging.md)
- [Memory and paging](memory-and-paging.md)
- [Scheduler and SMP](scheduler-and-smp.md)
- [Recovery](../install/recovery.md)
- [Reporting a vulnerability](../security/reporting-a-vulnerability.md)
