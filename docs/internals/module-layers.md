# Kernel module layers

The 26 top-level modules of the kernel crate group into seven layers ([`src/lib.rs:80-105`](../../src/lib.rs#L80-L105 "arch")). Boot runs once and hands off; the core layer owns the running system; the mechanisms are what a system call reaches; the device, trust and support layers are used from several places; and the platform layer, `arch`, is under all of it. Each arrow below is a "calls into" edge confirmed by a call site; the counts and the sites are on [Module dependencies](module-dependencies.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    bootl["Boot<br/>boot, entry"]:::trusted
    corel["Core<br/>kernel_core, process, sched, smp, userspace, services"]:::ring0
    mech["Mechanisms<br/>syscall, capabilities, ipc, memory, usercopy, interrupts, thought"]:::ring0
    dev["Devices<br/>hardware, bus, drivers"]:::ring0
    trust["Trust and data<br/>security, crypto, fs, elf"]:::ring0
    sup["Support<br/>sys, time, log"]:::ring0
    plat["Platform<br/>arch, x86_64 for release"]:::ring0
    bootl -->|init_platform_baseline, then core entry| corel
    corel -->|spawn, address spaces| mech
    corel -->|claims, broker seed| dev
    corel -->|manifest and path check| trust
    mech -->|broker grants| dev
    mech -->|capsule verify| trust
    plat -->|syscall entry, traps| mech
    mech -->|paging, counters| plat
    dev -->|IOMMU domains| mech
    sup -->|time counter, CPU registers| plat
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The layers

| Layer | Modules | Why it sits there |
|---|---|---|
| Boot | `boot`, `entry` | `kernel_entry` in `nonos_main.rs` calls `boot::main::init_core_systems`, then `kernel_core::microkernel_init` and `microkernel_main` ([`src/nonos_main.rs:112-120`](../../src/nonos_main.rs#L112-L120 "microkernel_main")). |
| Core | `kernel_core`, `process`, `sched`, `smp`, `userspace`, `services` | Owns processes, the scheduler, the CPUs and init; `microkernel_main` creates the init process and calls `run_init` ([`src/kernel_core/init/entry/microkernel_main.rs:54-79`](../../src/kernel_core/init/entry/microkernel_main.rs#L54-L79 "run_init")). |
| Mechanisms | `syscall`, `capabilities`, `ipc`, `memory`, `usercopy`, `interrupts`, `thought` | What a system call reaches. `thought` is declared but has no caller in `src/` yet ([`src/thought/mod.rs:16-21`](../../src/thought/mod.rs#L16-L21 "thought")). |
| Devices | `hardware`, `bus`, `drivers` | The broker and the PCI layer under it ([hardware](hardware.md)). |
| Trust and data | `security`, `crypto`, `fs`, `elf` | Admission, primitives, the encrypted volume and the ELF loader. |
| Support | `sys`, `time`, `log` | Clock, serial, log; called from every layer. |
| Platform | `arch` | Everything CPU-specific. Any target but x86_64 needs the `nonos-arch-preview` feature ([`src/lib.rs:30-34`](../../src/lib.rs#L30-L34 "nonos-arch-preview")). |

`arch` sits under the mechanisms and also calls up into them: the x86_64 syscall shim calls `syscall::contract::dispatch`, and an unknown number goes to `process::foreign::redirect` ([`src/arch/x86_64/syscall/manager/entry.rs:57-71`](../../src/arch/x86_64/syscall/manager/entry.rs#L57-L71 "contract_dispatch")). The layers are a reading aid, not a rule the build enforces: `userspace` calls `kernel_core` more than any other pair of modules does (see [Module dependencies](module-dependencies.md)).

## Limits

- The layers say nothing about runtime order beyond boot; the init order is on [userspace](userspace.md).
- `sched` is a frozen re-export of `process::scheduler`, listed as a module because the crate still declares it ([`src/sched/mod.rs:16-21`](../../src/sched/mod.rs#L16-L21 "FROZEN")).

## Check it yourself

```
grep -n "^pub mod" src/lib.rs
grep -rn "crate::kernel_core::" src/userspace --include=*.rs | wc -l
```

See also the [source map](README.md) and [Architecture](../overview/architecture.md).
