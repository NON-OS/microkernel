# Module dependencies

The [layers](module-layers.md) say where each module sits; this page says who calls whom. Each edge is "calls into", backed by one call site cited below and by a count: the number of `crate::<callee>::` paths in the source of the caller, comments included, taken on 2026-12-14 with the command under "Check it yourself". The figure is the trunk of 14 modules; the rest are in the second table.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    boot["boot"]:::trusted
    kcore["kernel_core"]:::ring0
    user["userspace"]:::ring0
    proc["process"]:::ring0
    sysc["syscall"]:::ring0
    arch["arch"]:::ring0
    mem["memory"]:::ring0
    hw["hardware"]:::ring0
    sec["security"]:::ring0
    cry["crypto"]:::ring0
    caps["capabilities"]:::ring0
    uc["usercopy"]:::ring0
    svc["services"]:::ring0
    intr["interrupts"]:::ring0
    boot -->|init_platform_baseline| kcore
    kcore -->|create_process| proc
    kcore -->|run_init| user
    kcore -->|spawn gates| sec
    user -->|capsule_spawn, 486| kcore
    user -->|lifecycle register| svc
    arch -->|contract dispatch| sysc
    arch -->|foreign redirect, faults| proc
    sysc -->|token types| caps
    sysc -->|copies, 175| uc
    sysc -->|broker calls, 163| hw
    sysc -->|current process, 236| proc
    proc -->|exit drains| hw
    proc -->|frames| mem
    intr -->|guest tick| proc
    hw -->|IOMMU, 116| mem
    hw -->|id-cert verify| sec
    sec -->|hashes, 92| cry
    caps -->|constant time| cry
    uc -->|direct map| mem
    mem -->|paging| arch
    svc -->|process state| proc
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The trunk

| Edge | Count | One site |
|---|--:|---|
| boot to kernel_core | 1 | [`src/boot/main/core_init/init_core_systems.rs:72`](../../src/boot/main/core_init/init_core_systems.rs#L72 "init_platform_baseline") |
| kernel_core to process | 104 | [`src/kernel_core/init/entry/microkernel_main.rs:54`](../../src/kernel_core/init/entry/microkernel_main.rs#L54 "create_process") |
| kernel_core to userspace | 5 | [`src/kernel_core/init/entry/microkernel_main.rs:83`](../../src/kernel_core/init/entry/microkernel_main.rs#L83 "run_init") |
| kernel_core to security | 70 | [`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:39`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L39 "verify_capsule_digest") |
| userspace to kernel_core | 486 | [`src/userspace/capsule_lab_probe/spawn.rs:29`](../../src/userspace/capsule_lab_probe/spawn.rs#L29 "capsule_spawn") |
| userspace to services | 75 | [`src/userspace/init/capsule_boot/run.rs:35`](../../src/userspace/init/capsule_boot/run.rs#L35 "register") |
| arch to syscall | 9 | [`src/arch/x86_64/syscall/manager/entry.rs:73`](../../src/arch/x86_64/syscall/manager/entry.rs#L73 "contract_dispatch") |
| arch to process | 92 | [`src/arch/x86_64/syscall/manager/entry.rs:59`](../../src/arch/x86_64/syscall/manager/entry.rs#L59 "redirect"), [`src/arch/trap/contract/policy.rs:32`](../../src/arch/trap/contract/policy.rs#L32 "terminate_process_on_fault") |
| syscall to capabilities | 76 | [`src/syscall/contract/capability.rs:23`](../../src/syscall/contract/capability.rs#L23 "CapabilityToken") |
| syscall to usercopy | 175 | [`src/syscall/microkernel/local_image.rs:32`](../../src/syscall/microkernel/local_image.rs#L32 "copy_from_user") |
| syscall to hardware | 163 | [`src/syscall/microkernel/device.rs:39`](../../src/syscall/microkernel/device.rs#L39 "claim_device") |
| syscall to process | 236 | [`src/syscall/contract/capability.rs:42`](../../src/syscall/contract/capability.rs#L42 "current_process") |
| process to hardware | 11 | [`src/process/exit/devices.rs:46`](../../src/process/exit/devices.rs#L46 "release_all_for_pid") |
| process to memory | 71 | [`src/process/address_space/frame_ref.rs:42`](../../src/process/address_space/frame_ref.rs#L42 "free") |
| interrupts to process | 58 | [`src/interrupts/isr/timer_trampoline/guest_stop.rs:33`](../../src/interrupts/isr/timer_trampoline/guest_stop.rs#L33 "on_user_tick") |
| hardware to memory | 116 | [`src/hardware/broker/confine/attach.rs:56`](../../src/hardware/broker/confine/attach.rs#L56 "translates") |
| hardware to security | 137 | [`src/hardware/piix_ide_capsule/spawn.rs:29`](../../src/hardware/piix_ide_capsule/spawn.rs#L29 "IdCertVerifyError") |
| security to crypto | 92 | [`src/security/attest_doc/produce_judge.rs:27`](../../src/security/attest_doc/produce_judge.rs#L27 "sha256") |
| capabilities to crypto | 3 | [`src/capabilities/token/verify.rs:22`](../../src/capabilities/token/verify.rs#L22 "ct_eq_64") |
| usercopy to memory | 5 | [`src/usercopy/walk/bounds.rs:20`](../../src/usercopy/walk/bounds.rs#L20 "DIRECTMAP_BASE") |
| memory to arch | 94 | [`src/memory/unified/init/clear_low_half.rs:22`](../../src/memory/unified/init/clear_low_half.rs#L22 "clear_low_half") |
| services to process | 24 | [`src/services/lifecycle/state/liveness.rs:24`](../../src/services/lifecycle/state/liveness.rs#L24 "get_process") |

The timer reaches the scheduler through the `sched` shim, `interrupts` to `sched` (6), which forwards to `process::scheduler` ([`src/interrupts/timer/tick.rs:40`](../../src/interrupts/timer/tick.rs#L40 "tick")).

## Other edges

| Edge | Count | One site |
|---|--:|---|
| ipc to crypto | 5 | [`src/ipc/nonos_inbox/take.rs:46`](../../src/ipc/nonos_inbox/take.rs#L46 "secure_zero") |
| fs to crypto / security | 31 / 21 | [`src/fs/cryptoblock/sector_open.rs:26`](../../src/fs/cryptoblock/sector_open.rs#L26 "chacha20poly1305"), [`src/fs/ramfs_capsule/spawn.rs:27`](../../src/fs/ramfs_capsule/spawn.rs#L27 "IdCertVerifyError") |
| elf to memory | 20 | [`src/elf/loader/core/map_image.rs:25`](../../src/elf/loader/core/map_image.rs#L25 "VirtAddr") |
| userspace to elf | 4 | [`src/userspace/capsule_attack/reloc.rs:28`](../../src/userspace/capsule_attack/reloc.rs#L28 "load_elf_entry_into") |
| process to smp | 67 | [`src/process/scheduler/dispatch/run_queue.rs:26`](../../src/process/scheduler/dispatch/run_queue.rs#L26 "lock_responsive") |
| smp to interrupts | 3 | [`src/smp/ipi/operations/call.rs:25`](../../src/smp/ipi/operations/call.rs#L25 "disable_interrupts_guard") |
| bus to drivers | 7 | [`src/bus/pci/config.rs:24`](../../src/bus/pci/config.rs#L24 "read32_unchecked") |
| drivers to memory | 21 | [`src/drivers/pci/types/bar.rs:17`](../../src/drivers/pci/types/bar.rs#L17 "PhysAddr") |
| log to sys | 4 | [`src/log/backend/serial.rs:33`](../../src/log/backend/serial.rs#L33 "Line") |
| sys to arch | 53 | [`src/sys/io/ops.rs:19`](../../src/sys/io/ops.rs#L19 "port_io") |
| time to arch | 3 | [`src/time/boot.rs:22`](../../src/time/boot.rs#L22 "read_time_counter") |

## What the counts show

`crypto` is called from `security`, `fs`, `ipc` and `capabilities`, and itself calls only `arch` (16), `sys` (10), `time` (3), `interrupts` (1) and `boot` (1), counted the same way. `arch` is called from every layer and also calls up: into `syscall` at entry and into `process` for guests and faults. `thought` has no edge in either direction ([`src/thought/mod.rs:16-21`](../../src/thought/mod.rs#L16-L21 "thought")).

## Limits

A count is a text measure, not a call graph: `use` lines, paths in comments and re-exports all count, and a call through a re-exported name (for example `sched` for `process::scheduler`) counts toward the name used.

## Check it yourself

```
cd src && grep -rhoE "crate::hardware::" syscall | wc -l
cd src && for m in arch boot crypto; do echo "$m $(grep -rhoE "crate::$m::" userspace | wc -l)"; done
```

See also the [source map](README.md) and the page of each module for its full wiring.
