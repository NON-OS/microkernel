# CPU shims, user entry context and DMA coherence

Three small parts of `src/arch` give the rest of the kernel one call each for a CPU step every architecture does differently: the CPU shims in `arch::cpu`, the user entry context in `arch::context`, and the DMA coherence answers in `dma_snoops_caches.rs`. Each is a free function with one `cfg(target_arch)` arm per architecture, so a caller never names an architecture type; part of [Architecture helpers](arch-helpers.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    spawn[process spawn] -->|setup_initial_user_pcb| setup[arch context]
    setup -->|entry_sp_valid| rule[entry stack rule]
    sched[scheduler] -->|switch_to_user_pcb| facade[arch context facade]
    facade -->|per arch switch| user[user mode]
    broker[hardware broker] -->|dma_snoops_caches| coh[DMA coherence]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    class spawn,setup,rule,sched,facade,broker,coh ring0
    class user ring3
```

## CPU shims

`arch::cpu` holds free functions that route through the active backend, `<Arch as ArchOps>`, so the implementation stays in one place per architecture ([`src/arch/cpu/mod.rs:17-21`](../../src/arch/cpu/mod.rs#L17-L21 "shims")). `src/arch/mod.rs` re-exports five of them at the top of `arch` ([`src/arch/mod.rs:89`](../../src/arch/mod.rs#L89 "cpu_yield")).

| Function | What it does | Called from |
|---|---|---|
| `cpu_yield` | Waits for the next interrupt without changing the mask: `hlt` on x86_64 ([`src/arch/cpu/cpu_yield.rs:25-30`](../../src/arch/cpu/cpu_yield.rs#L25-L30 "cpu_yield")), `wfi` on aarch64 and riscv64 ([`src/arch/cpu/cpu_yield.rs:34-39`](../../src/arch/cpu/cpu_yield.rs#L34-L39 "cpu_yield")) | The panic path ([`src/boot/panic/interrupts.rs:29`](../../src/boot/panic/interrupts.rs#L29 "cpu_yield")) |
| `idle_cpu` | Waits for an interrupt with interrupts opened for the wait. x86_64 and aarch64 return with them closed whatever they were going in ([`src/arch/cpu/idle_cpu.rs:28-52`](../../src/arch/cpu/idle_cpu.rs#L28-L52 "CLOSED"), [`src/arch/cpu/idle_cpu.rs:54-57`](../../src/arch/cpu/idle_cpu.rs#L54-L57 "CLOSED")); riscv64 returns them open ([`src/arch/cpu/idle_cpu.rs:70-72`](../../src/arch/cpu/idle_cpu.rs#L70-L72 "OPEN")) | The scheduler loop ([`src/process/scheduler/core.rs:87`](../../src/process/scheduler/core.rs#L87 "idle_cpu")), the exit park ([`src/process/exit/park.rs:75`](../../src/process/exit/park.rs#L75 "idle_cpu")) |
| `get_cpu_id` | The id of this CPU as the backend reports it ([`src/arch/cpu/get_cpu_id.rs:23-25`](../../src/arch/cpu/get_cpu_id.rs#L23-L25 "get_cpu_id")) | The log state ([`src/log/manager/state.rs:21`](../../src/log/manager/state.rs#L21 "get_cpu_id")), the panic end ([`src/boot/panic/end.rs:41`](../../src/boot/panic/end.rs#L41 "get_cpu_id")) |
| `dense_cpu_index` | The roster index on aarch64, whose hardware id is a sparse affinity; `None` elsewhere ([`src/arch/cpu/dense_cpu_index.rs:19-28`](../../src/arch/cpu/dense_cpu_index.rs#L19-L28 "MAX_CPUS")) | The scheduler CPU id ([`src/process/scheduler/api.rs:29-30`](../../src/process/scheduler/api.rs#L29-L30 "dense_cpu_index")), SMP CPU ids ([`src/smp/cpu_id.rs:69`](../../src/smp/cpu_id.rs#L69 "dense_cpu_index")) |
| `disable_interrupts`, `enable_interrupts` | Mask and unmask interrupts on this CPU through `ArchOps` ([`src/arch/cpu/disable_interrupts.rs:23-26`](../../src/arch/cpu/disable_interrupts.rs#L23-L26 "disable_interrupts"), [`src/arch/cpu/enable_interrupts.rs:23-27`](../../src/arch/cpu/enable_interrupts.rs#L23-L27 "enable_interrupts")) | The VA window ([`src/syscall/microkernel/memory/va/window.rs:28`](../../src/syscall/microkernel/memory/va/window.rs#L28 "enable_interrupts")), the IRQ mutex drop ([`src/sys/sync/irq_mutex/drop.rs:20`](../../src/sys/sync/irq_mutex/drop.rs#L20 "enable_interrupts")) |
| `interrupts_enabled` | Whether this CPU now takes interrupts ([`src/arch/cpu/interrupts_enabled.rs:23-25`](../../src/arch/cpu/interrupts_enabled.rs#L23-L25 "interrupts_enabled")) | The scheduler contract ([`src/process/scheduler/contract/backend.rs:28-29`](../../src/process/scheduler/contract/backend.rs#L28-L29 "interrupts_enabled")) |
| `read_time_counter` | The backend monotonic per-CPU tick counter, in a backend-defined unit ([`src/arch/cpu/read_time_counter.rs:22-26`](../../src/arch/cpu/read_time_counter.rs#L22-L26 "Monotonic")) | Exported only; callers use the copy in `src/arch/time_counter.rs` ([`src/arch/time_counter.rs:28-29`](../../src/arch/time_counter.rs#L28-L29 "read_time_counter")) |
| `report_ap_tsc_rate` | Logs which source gave the APs their TSC rate, on x86_64 only ([`src/arch/cpu/report_ap_tsc_rate.rs:20-26`](../../src/arch/cpu/report_ap_tsc_rate.rs#L20-L26 "APs")) | Secondary start ([`src/kernel_core/init/start_secondary.rs:44`](../../src/kernel_core/init/start_secondary.rs#L44 "report_ap_tsc_rate")) |

The x86_64 idle spins with interrupts open, instead of `sti; hlt`, when the LAPIC timer may not survive a halt ([`src/arch/cpu/idle_cpu.rs:35-46`](../../src/arch/cpu/idle_cpu.rs#L35-L46 "halt_safe")), and closes interrupts on the way out because its callers take scheduler locks right after ([`src/arch/cpu/idle_cpu.rs:47-51`](../../src/arch/cpu/idle_cpu.rs#L47-L51 "Callers")).

## User entry context

`arch::context` re-exports the `SavedUser` and `UserEntry` of the architecture being built, with the setup, switch and TLS entry points ([`src/arch/context/mod.rs:26-37`](../../src/arch/context/mod.rs#L26-L37 "SavedUser")).

- `setup_initial_user_pcb(pid, entry, user_sp)` refuses a stack pointer the instruction set cannot enter on with `NonUserStack` before any architecture records it ([`src/arch/context/setup.rs:30-35`](../../src/arch/context/setup.rs#L30-L35 "setup_initial_user_pcb")), then calls the builder of the architecture and maps its error to the shared `SetupError` of three cases ([`src/arch/context/setup.rs:24-28`](../../src/arch/context/setup.rs#L24-L28 "SetupError")). Process spawn calls it ([`src/kernel_core/process_spawn/context.rs:42`](../../src/kernel_core/process_spawn/context.rs#L42 "setup_initial_user_pcb")).
- `switch_to_user_pcb(pid)` hands the switch to the architecture: kernel stack, address space, FPU and the return to user mode ([`src/arch/context/facade.rs:17-30`](../../src/arch/context/facade.rs#L17-L30 "PCB")). The scheduler calls it ([`src/process/scheduler/selection/switching.rs:47`](../../src/process/scheduler/selection/switching.rs#L47 "switch_to_user_pcb")).
- `set_user_tls(base)` writes `MSR_FS_BASE` on x86_64 and `TPIDR_EL0` on aarch64 and returns true; riscv64 returns false, because its trap frame would overwrite a bare `tp` write ([`src/arch/context/tls.rs:17-45`](../../src/arch/context/tls.rs#L17-L45 "x86_64")). The thread call and the guest trap wait call it ([`src/syscall/microkernel/process/thread.rs:45`](../../src/syscall/microkernel/process/thread.rs#L45 "set_user_tls"), [`src/process/foreign/trap_wait.rs:57`](../../src/process/foreign/trap_wait.rs#L57 "set_user_tls")).

The entry stack rule is pure so a host proof mounts it ([`src/arch/context/entry_stack.rs:17-19`](../../src/arch/context/entry_stack.rs#L17-L19 "stack")). For a stack whose exclusive top is a 16-byte boundary, x86_64 enters 8 bytes below it and aarch64 and riscv64 enter at the top itself:

[`src/arch/context/entry_stack.rs:45-50`](../../src/arch/context/entry_stack.rs#L45-L50 "entry_sp_for")
```rust
pub(crate) const fn entry_sp_for(isa: Isa, top: u64) -> u64 {
    match isa {
        Isa::X86_64 => top.saturating_sub(8),
        Isa::Aarch64 | Isa::Riscv64 => top,
    }
}
```

`entry_sp_valid_for` accepts any stack pointer on x86_64 and only a multiple of 16 on aarch64 and riscv64 ([`src/arch/context/entry_stack.rs:62-67`](../../src/arch/context/entry_stack.rs#L62-L67 "entry_sp_valid_for")). The user stack builder takes its entry pointer from `entry_stack_pointer` ([`src/kernel_core/process_spawn/user_stack.rs:88`](../../src/kernel_core/process_spawn/user_stack.rs#L88 "entry_stack_pointer")).

## DMA coherence answers

The hardware broker asks three questions of `dma_snoops_caches.rs`, each answered at compile time or from the device tree ([`src/arch/dma_snoops_caches.rs:17-19`](../../src/arch/dma_snoops_caches.rs#L17-L19 "coherence")):

| Function | Answer | Caller |
|---|---|---|
| `dma_snoops_caches` | True only on x86_64 ([`src/arch/dma_snoops_caches.rs:30-32`](../../src/arch/dma_snoops_caches.rs#L30-L32 "dma_snoops_caches")) | DMA map install writes a grant out of the caches when it is false or the grant is uncached ([`src/hardware/broker/dma/map/install.rs:45`](../../src/hardware/broker/dma/map/install.rs#L45 "dma_snoops_caches")) |
| `pci_dma_coherent` | The host bridge of the device tree on aarch64, true elsewhere ([`src/arch/dma_snoops_caches.rs:37-42`](../../src/arch/dma_snoops_caches.rs#L37-L42 "pci_dma_coherent")) | The PCI record sets `DEVICE_FLAG_DMA_NONCOHERENT` when false ([`src/hardware/broker/table/pci_record.rs:43`](../../src/hardware/broker/table/pci_record.rs#L43 "pci_dma_coherent")) |
| `uncached_grants_need_uncached_frames` | True only on aarch64 ([`src/arch/dma_snoops_caches.rs:48-50`](../../src/arch/dma_snoops_caches.rs#L48-L50 "uncached_grants_need_uncached_frames")) | The uncached DMA pool ([`src/hardware/broker/dma/map/uncached.rs:28`](../../src/hardware/broker/dma/map/uncached.rs#L28 "uncached_grants_need_uncached_frames")) |

## Limits

- `set_user_tls` reports failure on riscv64 until its trap frame carries `tp` ([`src/arch/context/tls.rs:23-24`](../../src/arch/context/tls.rs#L23-L24 "returns")).
- `report_ap_tsc_rate` does nothing outside x86_64, where every CPU reads one system counter ([`src/arch/cpu/report_ap_tsc_rate.rs:21-22`](../../src/arch/cpu/report_ap_tsc_rate.rs#L21-L22 "calibrates")).
- On riscv64 `pci_dma_coherent` answers true until its host bridge is read as on aarch64 ([`src/arch/dma_snoops_caches.rs:34-36`](../../src/arch/dma_snoops_caches.rs#L34-L36 "x86_64")).

## Check it yourself

```sh
cargo test --manifest-path userland/el0_switch_proofs/Cargo.toml
grep -rn "crate::arch::cpu::" src --include=*.rs
grep -rn "dma_snoops_caches\|pci_dma_coherent" src/hardware
```
