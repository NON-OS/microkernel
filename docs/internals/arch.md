# arch

`src/arch/` is everything specific to a CPU: an arch-neutral surface at the top of the directory, and behind `cfg(target_arch)` one backend for x86_64, aarch64 or riscv64. x86_64 is the release target; any other architecture is refused at compile time unless the `nonos-arch-preview` feature is set ([`src/lib.rs:34`](../../src/lib.rs#L34 "compile_error")). The rest of the kernel names `crate::arch::...` and never a backend, and `src/arch/mod.rs` resolves that to the one backend compiled for the target ([`src/arch/mod.rs:118`](../../src/arch/mod.rs#L118 "Arch")).

The directory holds 2,278 Rust files: 1,042 under `x86_64/`, 722 under `aarch64/`, 210 under `riscv64/`, and the rest in the neutral surface (counted with the command under Check it yourself, 2026-12-14).

## One surface, one backend

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    kernel["kernel modules"] -->|crate::arch| neutral["neutral surface"]
    neutral -->|cfg x86_64| x86["x86_64 release"]
    neutral -->|cfg aarch64 and preview| arm["aarch64 preview"]
    neutral -->|cfg riscv64 and preview| rv["riscv64 preview"]
    capsule["capsule syscall"] -->|syscall instruction| entry["syscall_handler"]
    entry -->|known number| dispatch["syscall contract dispatch"]
    entry -->|unknown number| foreign["process::foreign::redirect"]
    foreign -->|no supervisor| enosys["ENOSYS"]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class kernel,neutral,x86,arm,rv,entry,dispatch,foreign ring0
    class capsule ring3
    class enosys refused
```

## The neutral surface

`ArchOps` is the trait each backend implements: halt, interrupt enable and disable, and the enabled check among others ([`src/arch/abi.rs:36`](../../src/arch/abi.rs#L36 "ArchOps")). `Arch` is aliased to `x86_64::abi::X86_64`, `aarch64::abi::Aarch64` or `riscv64::abi::Riscv64` by target ([`src/arch/mod.rs:114-118`](../../src/arch/mod.rs#L114-L118 "Arch")). Beside the trait, the top of the directory holds the neutral modules (`cpu`, `paging`, `interrupt_controller`, `trap`, `port_io`, `console`, `wall_clock`, `firmware_table`, `user_access`, `wake_timer`) and single-purpose bridges the kernel calls by name, such as `run_without_interrupts`, `read_time_counter`, `remap_pci_windows` and `active_page_table_root` ([`src/arch/mod.rs:63`](../../src/arch/mod.rs#L63 "remap_pci_windows")).

`park_stack` owns where an idle CPU waits: a CPU parks on the kernel stack of the process it last ran, so that stack is freed only once the CPU has a process again; `run_on_task_stack` is how `microkernel_main` moves `init` off the boot stack ([`src/arch/park_stack.rs:62`](../../src/arch/park_stack.rs#L62 "run_on_task_stack")).

## The x86_64 syscall entry

`syscall_handler` is the `#[no_mangle]` C entry the assembly calls. It runs the speculation barrier on entry and the CPU buffer clear on exit around the dispatch ([`src/arch/x86_64/syscall/manager/entry.rs:24`](../../src/arch/x86_64/syscall/manager/entry.rs#L24 "syscall_handler")). An unknown number goes to the foreign-process supervisor, else `ENOSYS`; a foreign guest that names a native number is refused with `EPERM` before the capability table ([`src/arch/x86_64/syscall/manager/entry.rs:59`](../../src/arch/x86_64/syscall/manager/entry.rs#L59 "redirect"), [`src/arch/x86_64/syscall/manager/entry.rs:69`](../../src/arch/x86_64/syscall/manager/entry.rs#L69 "native")).

The MSRs are per CPU. `init` programs LSTAR, STAR and SFMASK and sets `EFER.SCE` once on the boot CPU; `init_ap` refuses until the boot CPU has done so, since an AP without them takes the first user `syscall` as an invalid opcode ([`src/arch/x86_64/syscall/manager/init.rs:44-49`](../../src/arch/x86_64/syscall/manager/init.rs#L44-L49 "init_ap")):

```rust
pub fn init_ap() -> Result<(), &'static str> {
    if !BOOT_CPU_PROGRAMMED.load(Ordering::SeqCst) {
        return Err("syscall not initialized on the boot cpu");
    }
    program_this_cpu()
}
```

## The x86_64 backend

| Directory | Holds |
|---|---|
| `gdt/`, `idt/` | GDT, TSS, per-CPU segments and guard stacks; the IDT gates ([`gdt/ops_init.rs:27`](../../src/arch/x86_64/gdt/ops_init.rs#L27 "init"), [`idt/ops/init.rs:34`](../../src/arch/x86_64/idt/ops/init.rs#L34 "init")) |
| `interrupt/` | `apic/` (xAPIC and x2APIC, timer, IPIs, AP bring-up), `ioapic/`, `pic/`, `broker/` ([`interrupt/apic/init.rs:33`](../../src/arch/x86_64/interrupt/apic/init.rs#L33 "init"), [`interrupt/apic/init_ap.rs:29`](../../src/arch/x86_64/interrupt/apic/init_ap.rs#L29 "init_ap_lapic")) |
| `syscall/` | the entry, MSR programming ([`syscall/msr.rs:62`](../../src/arch/x86_64/syscall/msr.rs#L62 "IA32_LSTAR")) |
| `paging/` | CR3, the boot identity map, PCID invalidation |
| `iommu/` | VT-d and AMD-Vi: `backend/`, `unit/`, `mapping/`, `remap/`, `tables/`, `acs/` ([`iommu/backend/select.rs:28`](../../src/arch/x86_64/iommu/backend/select.rs#L28 "select_vendor"), [`iommu/backend/dispatch.rs:40`](../../src/arch/x86_64/iommu/backend/dispatch.rs#L40 "map")) |
| `acpi/` | MADT, FADT, HPET, DMAR parsing, AML ([`src/arch/x86_64/acpi/parser/madt/parse.rs:31`](../../src/arch/x86_64/acpi/parser/madt/parse.rs#L31 "parse_madt")) |
| `cpu/`, `time/`, `pat/`, `smm/`, `watchdog/` | CPUID, MSRs, topology, TSC, xstate; clocks; PAT; SMM; the watchdog |
| `boot/`, `multiboot/`, `uefi/`, `asm/` | the boot stage machine, its entry environments, `start.S` and `syscall.S` |
| `guest/`, `hypervisor/` | foreign-guest frames; hypervisor detection |

Paths in the table are under `src/arch/x86_64/`. There is no x86_64 `smp/` directory: AP startup is `interrupt/apic/ipi_ap.rs` and `init_ap.rs` with `syscall::init_ap`, driven from the top-level [smp](process.md#smp) module.

## Wiring

- [memory](memory.md) drives `paging/` and uses `run_without_interrupts`; the IOMMU backend implements `memory::iommu` vendor types.
- [interrupts](interrupts.md) builds its IDT with the IPI and LVT gates from `interrupt_controller` and `interrupt/apic`.
- [syscall](syscall.md) and [process](process.md) are reached from `syscall_handler`.

## Limits

- aarch64 and riscv64 are preview backends for QEMU bring-up, not release targets ([`src/lib.rs:34`](../../src/lib.rs#L34 "compile_error")); see [aarch64](../architectures/aarch64.md) and [riscv64](../architectures/riscv64.md).
- `iommu_window` is built only off x86_64 ([`src/arch/mod.rs:54`](../../src/arch/mod.rs#L54 "iommu_window")).

## Check it yourself

```sh
for d in src/arch src/arch/x86_64 src/arch/aarch64 src/arch/riscv64; do echo "$d $(find $d -name '*.rs' | wc -l)"; done
grep -n 'pub type Arch' src/arch/mod.rs
```

See also: [x86_64](../architectures/x86_64.md), [PCI and ACPI](../kernel/pci-and-acpi.md), [IOMMU](../kernel/iommu.md).
