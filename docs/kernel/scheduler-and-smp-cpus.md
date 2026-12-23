# Scheduler and SMP: CPUs and per-CPU state

This page covers how many CPUs run, how the other CPUs start, and the state each CPU keeps.

## How many CPUs run

NONOS runs [SMP](../overview/glossary-rollback-index.md#smp): it starts every CPU the firmware enables in the ACPI MADT, up to `MAX_CPUS`, 256 ([`src/smp/constants.rs:20`](../../src/smp/constants.rs#L20 "MAX_CPUS")). `secondaries` keeps every enabled processor entry and drops duplicates, placeholders, entries past the limit, and APIC ids above `0xFE` while the APIC is in xAPIC mode ([`src/smp/topology/detection/probe_x86_64/mod.rs:71-108`](../../src/smp/topology/detection/probe_x86_64/mod.rs#L71-L108 "secondaries")). The CPUID count is used only on a machine with no MADT. It prints one line, for example `[SMP] madt aps=3 disabled=0 duplicate=0 invalid=0 unaddressable=0 over_limit=0`.

This needs the `nonos-smp` kernel feature. The build configuration sets `smp` to true in `nonos.toml:20`, which is also the default in [`tools/nix/config.nix:127`](../../tools/nix/config.nix#L127 "about"), and that adds `nonos-smp` to the image `features` ([`tools/nix/config.nix:144`](../../tools/nix/config.nix#L144 "for")). None of the six `profiles` drops it, so every image built from the shipped `nonos.toml` starts every core ([`tools/nix/config.nix:109-158`](../../tools/nix/config.nix#L109-L158 "profiles")). On x86_64 a kernel built without the feature runs everything on the boot CPU, because `start_secondary_cpus` then does nothing ([`src/kernel_core/init/start_secondary.rs:21-31`](../../src/kernel_core/init/start_secondary.rs#L21-L31 "start_secondary_cpus")). A `nonos.toml` with `smp = false` builds one, and so does an `mk/` lane run with `NONOS_SMP=0`; otherwise `nonos_kernel_build` adds `nonos-smp` to every lane (`mk/05-smp.mk`), and every `mk/` QEMU lane boots `QEMU_SMP` CPUs, 4 by default. `nonos-ci/check-smp-default.py`, run by the static checks, fails when any of that drops back to one CPU.

The boot CPU registers itself first. `init_bsp` records its APIC id, marks descriptor 0 online, runs the topology detection and fills per-CPU block 0 ([`src/smp/init/bsp.rs:28-58`](../../src/smp/init/bsp.rs#L28-L58 "init_bsp")).

## Starting the other CPUs

Each [application processor](../overview/glossary-amnesic-boot.md#application-processor) (AP) is started by the boot CPU (BSP) in `start_aps`, the last stage of kernel init ([`src/smp/init/ap_start.rs:29-91`](../../src/smp/init/ap_start.rs#L29-L91 "start_aps")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant BSP
    participant AP
    BSP->>BSP: map the trampoline at 0x8000
    BSP->>BSP: map a 64 KiB stack, descriptor Starting
    BSP->>AP: INIT, STARTUP, STARTUP
    AP->>AP: ap_entry claims its start
    AP->>AP: LAPIC, GDT, IDT, protections, timer
    AP->>AP: sti, then publish Online
    BSP->>BSP: next AP, then remove the trampoline map
```

1. The real-mode trampoline sits at physical `AP_TRAMPOLINE_ADDR`, `0x8000` ([`src/smp/constants.rs:24`](../../src/smp/constants.rs#L24 "AP_TRAMPOLINE_ADDR")). The low half of the kernel tables is empty by now, so `install` maps 16 pages there read and execute for the duration ([`src/smp/init/ap_identity.rs:49-70`](../../src/smp/init/ap_identity.rs#L49-L70 "install")).
2. For each AP, `allocate` maps a 64 KiB stack at `PERCPU_STACKS_BASE` plus the CPU number times 64 KiB ([`src/smp/init/stack.rs:26-36`](../../src/smp/init/stack.rs#L26-L36 "PERCPU_STACKS_BASE")), and `configure_descriptor` marks the CPU descriptor `Starting` ([`src/smp/init/ap_unit/prepare.rs:26-33`](../../src/smp/init/ap_unit/prepare.rs#L26-L33 "configure_descriptor")). `write_per_ap_context` patches the page-table root, stack, entry point and CPU number into the trampoline, and refuses a page-table root above 4 GiB ([`src/smp/trampoline/install.rs:69-72`](../../src/smp/trampoline/install.rs#L69-L72 "write_per_ap_context")).
3. `start_ap` sends INIT and two STARTUP interrupts. The boot CPU waits `AP_ENTRY_TIMEOUT_MS`, 1000 ms, for the AP to enter, then `AP_ONLINE_TIMEOUT_MS`, 1000 ms, for it to come online ([`src/smp/init/ap_unit/wait.rs:33-34`](../../src/smp/init/ap_unit/wait.rs#L33-L34 "AP_ENTRY_TIMEOUT_MS")). An AP that never entered is parked with INIT by `abandon` (`src/smp/init/ap_unit.rs`). One that entered and missed the online deadline is asked to park, below.
4. CPU numbers come from `next_cpu_id` and are never reused, even for an AP that failed, so the numbers of live CPUs can have gaps ([`src/smp/init/ap_start.rs:50-68`](../../src/smp/init/ap_start.rs#L50-L68 "next_cpu_id")).

On the AP, `ap_entry` first claims its start, so an AP the boot CPU gave up on never runs as that CPU number ([`src/smp/ap/entry.rs:29-50`](../../src/smp/ap/entry.rs#L29-L50 "ap_entry")). `bring_up` then sets up its local APIC, its per-CPU block, its GDT and TSS, its extended state, its stack guards, the shared IDT, its syscall registers and CPU protections, and its own 100 Hz timer, all with interrupts masked ([`src/smp/ap/bring_up.rs:28-69`](../../src/smp/ap/bring_up.rs#L28-L69 "bring_up")). `go_live` enables interrupts and only then calls `publish`, because an online CPU takes [TLB shootdowns](../overview/glossary-stark-proof.md#tlb-shootdown) by interrupt. It then serves any shootdown that marked it while it was still starting (`src/smp/ap/go_live.rs`, `src/smp/ap/online.rs`).

For each AP the boot CPU prints `[SMP] ap=N apic=M` followed by `online`, `no response, parked`, `timeout after entry`, or `startup failed:` with the reason the IPIs could not be sent (`src/smp/init/ap_unit.rs`).

### An AP that misses its online deadline

An AP that entered runs kernel code on the kernel tables, so it cannot simply be reset: INIT landing inside a step of `bring_up` that holds the paging manager or the allocator would leave that lock held for good. It is parked in three steps (`src/smp/init/ap_unit.rs`, `src/smp/ap/park.rs`, `src/smp/boot_claim.rs`):

1. The boot CPU moves the claim word of the AP from `ENTERED` to `PARK_ASKED`.
2. The AP, at the `checkpoint` that follows every step of `bring_up`, where it holds no lock, moves it to `PARKED` and halts with interrupts masked. `scripts/check_ap_checkpoints.py` holds `bring_up` to that shape.
3. Only after seeing `PARKED`, within `AP_PARK_TIMEOUT_MS`, 100 ms, does the boot CPU send INIT. Then the descriptor goes back to `Offline` and the line is `[SMP] cpu N abandoned at bring-up: missed its online deadline; parked and reset by INIT`.

An AP that does not park in time, or whose INIT fails, prints `[SMP] cpu N stuck at bring-up: ...` and stays `Starting`, a shootdown target, so the deadline of the next kernel shootdown stops the machine instead of leaving it unflushed. One that passed its last checkpoint before the request goes online and prints `online, late`. After the last one, `start_aps` reads `cpus_online` and prints `[SMP] answered=N online=M` ([`src/smp/init/ap_start.rs:84-89`](../../src/smp/init/ap_start.rs#L84-L89 "cpus_online")), and `start_secondary_cpus` prints one summary, such as `[SMP-PROOF] cpu_count=4 PASS` when any AP came up, `UP` when none did, or `FAIL` with a reason ([`src/kernel_core/init/start_secondary.rs:21-51`](../../src/kernel_core/init/start_secondary.rs#L21-L51 "start_secondary_cpus")). The count is the number of CPUs online, the boot CPU included.

An AP runs user processes only if its syscall registers were set and its CPU protections match those of the boot CPU. Otherwise `finish` prints `[SMP] cpu=N runs no user code` and the CPU only takes interrupts and shootdowns ([`src/smp/ap/user_setup.rs:48-61`](../../src/smp/ap/user_setup.rs#L48-L61 "finish")).

## Per-CPU state

Each CPU has one 4096-byte `PerCpuData` block in a static array of `MAX_CPUS` blocks ([`src/smp/percpu/types.rs:33-73`](../../src/smp/percpu/types.rs#L33-L73 "PerCpuData"), [`src/smp/percpu/operations/storage.rs:23`](../../src/smp/percpu/operations/storage.rs#L23 "MAX_CPUS")). The syscall entry stub and some inline assembly address the block by fixed offsets, so the offsets of four fields are asserted at build time: a change that moves `SELF_PTR` or its neighbours fails the build rather than the stub ([`src/smp/percpu/layout.rs:24-28`](../../src/smp/percpu/layout.rs#L24-L28 "SELF_PTR")).

| Offset | Field | Use |
|---|---|---|
| `0x00` | `self_ptr` | address of this block |
| `0x08` | `cpu_id` | CPU number |
| `0x20` | `kernel_stack_top` | the stack the syscall entry switches to |
| `0x28` | `user_stack_saved` | the user stack saved on syscall entry |

The other fields are read from Rust only: the current process, the time slice and reschedule flag, whether the current tick came from user mode, the active address-space id for shootdown targeting, and the time of the last tick. In kernel mode the GS base points at the block, and in user mode it is zero, as `init_bsp` and the entry paths arrange ([`src/smp/percpu/operations/storage.rs:36-66`](../../src/smp/percpu/operations/storage.rs#L36-L66 "init_bsp")).

Not every entry path swaps the base yet. The NMI, `#NM`, `#MF` and `#VE` vectors, the keyboard and mouse vectors and `int 0x80` can arrive from user mode without a `swapgs`, so kernel code there runs on the user GS base. That is why `cpu_id` finds the current CPU from its local APIC id, not from GS, and halts a CPU whose id is in no descriptor rather than guess ([`src/smp/cpu_id.rs:40-59`](../../src/smp/cpu_id.rs#L40-L59 "cpu_id")). Guessing 0 would let it act as the boot CPU with that CPU current process and [capabilities](../overview/glossary-boot-root-record.md#capability).
