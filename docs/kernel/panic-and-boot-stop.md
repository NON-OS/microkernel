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

A boot stop, an install or loader refusal and a refused handoff end in a loop that masks interrupts and halts the CPU, as `halt` does (`src/arch/x86_64/abi.rs:30-36`): no session has started, so nothing is held to wipe. A panic, a kernel CPU exception, an exhausted heap and a shootdown timeout come mid-session, and each leaves through the panic path, which wipes the heap and powers off (below). NONOS does not restart the machine on its own. Nothing in the kernel arms, feeds or stops the chipset watchdog that `detect_tco_watchdog` can find (`src/arch/x86_64/watchdog/mod.rs:28-29`). Whether firmware ever leaves one running was not tested in this release.

## What to do after a stop

- Read the band. A boot stop names the step that failed, and the step names the subsystem. A panic names the source file and line.
- If the machine has a serial port, the console has the full sequence before the stop. On a running Standard image the Terminal `log` command shows the same lines; after a stop the Terminal is not running.
- Try another [boot mode](../install/boot-modes.md). Safe Mode starts no network, no audio driver and no optional app.
- Report the machine with the step text; see [report a machine](../hardware/report.md) and [troubleshooting](../install/troubleshooting.md).

## A boot step fails

A [boot stop](../overview/glossary-amnesic-boot.md#boot-stop) goes through `stop` (`src/boot/stop.rs:25-42`). It prints `[FATAL] <step>: <detail>` on the serial console, draws a notice band titled `NONOS BOOT STOPPED` with the step, the detail and a hint line pointing to the serial log, and halts. Stages of kernel init call it through `fatal`, which first prints the step as an `[ERROR]` line (`src/kernel_core/init/entry/fatal.rs:22-25`).

These are the steps that stop the boot this way, with the step text the `[FATAL]` line and the band show:

| Step text | Where |
|---|---|
| `arch GDT init failed` | `init_cpu_tables` (`src/boot/main/core_init/cpu_tables.rs:28`) |
| `arch syscall init failed` | `syscall::init` in `init_cpu_tables` (`src/boot/main/core_init/cpu_tables.rs:32`) |
| `preemption timer install failed` | `install_on_bsp` (`src/boot/main/core_init/init_core_systems.rs:47`) |
| `security: speculation mitigations failed` | `speculation::init` (`src/kernel_core/init/entry/init_core_services.rs:31`); `init` returns `Ok` on every path, so this stop never happens in this release (`src/security/hardening/speculation/init.rs:22-38`, `src/security/hardening/spectre_mitigations/init.rs:28-52`) |
| `crypto: init_rng failed` | `init_rng` (`src/kernel_core/init/entry/init_core_services.rs:35`) |
| `ipc: init_ipc_secret failed` | `init_ipc_secret` (`src/kernel_core/init/entry/init_core_services.rs:38`) |
| `smp: init_bsp failed` | `init_bsp` (`src/kernel_core/init/entry/init_core_services.rs:41`) |
| `memory: init_unified_vm failed` | `init_unified_vm` (`src/kernel_core/init/entry/init_vm_and_protection.rs:29`) |
| `memory: init_mmu failed` | `init_mmu`, a CPU without NX (`src/kernel_core/init/entry/init_vm_and_protection.rs:42`) |
| `memory: protection flags unreadable` | `protection_flags` (`src/kernel_core/init/entry/init_vm_and_protection.rs:47`) |
| `cpu: SSE bring-up failed` | `enable_sse_avx` (`src/kernel_core/init/entry/init_extended_state.rs:31`) |
| `Init process creation failed` | `boot::stop` after `create_process` (`src/kernel_core/init/entry/microkernel_main.rs:50`) |
| `Init address space creation failed` | `create_address_space` (`src/kernel_core/init/entry/microkernel_main.rs:56`) |
| `Init kernel stack allocation failed` | `allocate_kernel_stack` (`src/kernel_core/init/entry/microkernel_main.rs:60`) |

Three of these show no band. `memory: init_mmu failed`, `memory: protection flags unreadable` and `cpu: SSE bring-up failed` happen after the low identity map is gone and before the kernel maps the framebuffer, so they reach the serial console only; see the next section.

One more step stops without a band. If the hardware reports memory encryption and turning it on fails, `init_memory_encryption` prints `[FATAL] memory encryption: hardware fault during enable` and halts, rather than run in plaintext on a machine that claims otherwise (`src/boot/main/init_memory_encryption.rs:25-53`).

`stop` halts only the CPU that calls it. The last three steps run after the other CPUs have started; they stay in their idle loops with nothing to run.

## Which screen the band is drawn on

`screen` picks the framebuffer: the mapping of the kernel once `init_arch_framebuffer` has made it, and before that the loader identity mapping of the firmware framebuffer, while that mapping still exists (`src/sys/boot_log/screen.rs:26-54`). `show_notice` then fills a band across the top and writes the lines, without allocating and without taking a lock (`src/sys/boot_log/notice_screen.rs:34-47`).

Two cases show nothing on the panel. A stop between the removal of the low identity map in `init_vm_and_protection` and the framebuffer mapping later in kernel init has no framebuffer it may write to. A machine whose loader passed no framebuffer has none at all. In both cases the serial console is the only record; see [logging](logging.md).

## The two refusals before init

`microkernel_main` checks two things before it creates the first process. Nothing has been started yet, so there is nothing to undo.

If the person chose to install from the boot menu and the image was built without first-boot setup or without the installer capsule, `HAS_INSTALLER` is false (`src/kernel_core/init/entry/install_refusal.rs:28-29`). `refuse_install_without_installer` then shows `Install NONOS: this image has no installer`, says that nothing was written to any disk and that the person should restart and choose another entry, and halts (`src/kernel_core/init/entry/install_refusal.rs:38-51`).

If the kernel check of the bootloader refused it, or the boot carried no [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record) or loader [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) to check, `refuse_unchecked_loader` shows `The bootloader failed the kernel check` or `The bootloader could not be checked`, says that no program was started, and halts (`src/kernel_core/init/entry/loader_refusal.rs:31-52`). How that check works is on [boot chain and signatures](../security/boot-chain-and-signatures.md).

A refused handoff stops even earlier, before the kernel trusts any framebuffer. That case is on [boot handoff](boot-handoff.md).

## Kernel panic

A Rust panic in the kernel runs `panic` (`src/boot/panic/handler.rs:49-63`), which hands everything to `end` (`src/boot/panic/end.rs:30-44`):

1. `end` takes the panic path with one compare-and-swap on a word that holds the stage and the CPU that took it (`src/boot/panic/stage.rs:46-52`). Only that CPU prints and paints.
2. It prints `!!! KERNEL PANIC !!!` and the panic message, with its source location, on the serial console, and drains the debug ring there on kernels built with that feature.
3. `show` paints a red band across the top of the framebuffer with `KERNEL PANIC`, the source file and line, and `details on the serial console` (`src/sys/boot_log/panic_screen.rs:26-48`). Nothing is written to VGA text memory: 0xB8000 is in the address space of no process, and the write once faulted a panic raised in one.
4. `send_panic_ipi` stops every other CPU with an NMI, which arrives even at a CPU that spins with interrupts masked (`src/smp/panic_ipi.rs:30-35`). In `on_nmi` each one marks itself halted and stops (`src/smp/nmi/handle.rs:32-48`).
5. It prints `[ZEROSTATE] panic: cpus halted, wiping, powering off`, or `a cpu did not halt` in place of `cpus halted`, without the console lock, marks the wipe begun, then wipes the heap and powers off (`zerostate::panic_wipe_and_off`, `src/boot/panic/end.rs:51-60`).

A fault or a second panic raised by the CPU that took the path, before its wipe began, goes straight to step 4. Any other CPU that enters parks for the NMI, and so does any entry after the wipe began.

A power-off or reboot asked for after the panic path was taken parks too: `terminate` reads the panic stage before its own once-guard, so it never starts flushing disks and calling capsules while the panic path stops the CPUs (`src/security/zerostate/terminate.rs`). The other way round, a fault during the leave of a normal power-off or wipe escalates to the panic path, which wipes the heap and powers off: the power-off ends, wiped, without finishing its own wipe of process memory. A double fault runs on the 16 KiB of a CPU IST stack, in the kernel image `.bss`; the wipe keeps `sp` ± 64 KiB and the whole image, so it never reaches the stack it runs on (`src/security/zerostate/panic_stack.rs`).

## CPU exceptions

A page fault, a general protection fault and an invalid opcode first print a `[TRAP xx]` line through `dump_trap`, with the privilege level, the instruction and stack pointers, the code and stack segments, flags, CR3, the address-space id, the pid, the error code and, for a page fault, CR2 (`src/arch/x86_64/diag/dump_trap.rs:27-71`). `xx` is the short name of the exception: `PF`, `GP` or `UD`. Other exceptions print no `[TRAP xx]` line. A page fault prints its line before the kernel tries to resolve it, so a fault the kernel then resolves leaves a line too, and a fault from user mode adds the page-table walk to the address through `print_walk` (`src/arch/x86_64/diag/dump_trap.rs:68-70`).

The page-fault `handle` first tries to resolve the fault, such as a page mapped on demand or a copy-on-write page (`src/interrupts/handlers/exceptions/page_fault.rs:31-53`). If it cannot:

- In user mode, `terminate_user_process` ends the capsule with exit status -11 (`src/interrupts/handlers/exceptions/page_fault.rs:71-77`). The rest of the system keeps running. Other exceptions in user mode end the capsule the same way with their own status, such as -4 for an invalid opcode, passed to `exit_and_yield` (`src/interrupts/handlers/exceptions/opcode.rs:83`).
- In kernel mode, `kernel_panic` prints `[PANIC PF] fatal kernel fault, no recovery path rip=` with the instruction address and `-- to the panic path: wipe, power off`, through `emit_fatal_notice` (`src/arch/x86_64/diag/fatal_notice.rs:23-29`), and leaves through `fatal` (`src/interrupts/handlers/exceptions/page_fault.rs:78-94`, `src/boot/panic/end.rs:47-49`): it prints `[ZEROSTATE] fatal kernel fault`, then steps 4 and 5 of a panic. The kernel branch of every exception ends the same way, the double fault and the machine check included.

A kernel general protection fault prints its own `[PANIC GP]` line with the selector from the error code, through a local `emit_fatal_notice` (`src/interrupts/handlers/exceptions/gpf.rs:75-86`). A double fault uses `emit_fatal_notice_nolock`, which writes without taking the console lock, since the interrupted code may hold it (`src/interrupts/handlers/exceptions/double_fault.rs:30`).

This path paints nothing on the panel, so on a machine without a serial port the machine simply powers off.

## Kernel heap exhausted

When the kernel heap cannot satisfy an allocation, `alloc_error_handler` calls `handle_oom` (`src/lib.rs:52-56`). `handle_oom` prints `[OOM] ALLOCATION FAILED` with the requested size and alignment, dumps the memory-map and surface accounting, prints `[OOM] to the panic path: wipe, power off` and leaves through `fatal`, as a kernel fault does (`src/entry/oom.rs:28-44`). The module forbids allocation on this path, which is why `handle_oom` prints the size through the `print_dec` of the console and not the formatter. The heap is the 64 MiB described on [memory and paging](memory-and-paging.md).

## TLB shootdown timeout

When a CPU changes a page table and another CPU has not acknowledged the flush after `SHOOTDOWN_TIMEOUT_MS`, `fail_timed_out` prints `[FATAL] TLB shootdown timeout outstanding=n ms=2000`, reports where each CPU last was, and leaves through `fatal`, which stops the other CPUs, wipes and powers off (`src/memory/paging/manager/shootdown/slow.rs:45-53`). A stale translation could reach memory that was freed, so the kernel does not continue. See [scheduler and SMP](scheduler-and-smp.md).

## See also

- [Boot handoff](boot-handoff.md)
- [Logging](logging.md)
- [Memory and paging](memory-and-paging.md)
- [Scheduler and SMP](scheduler-and-smp.md)
- [Recovery](../install/recovery.md)
- [Reporting a vulnerability](../security/reporting-a-vulnerability.md)
