# Guest register files, hypervisor detection and VMBus

When NONOS runs as a virtual machine, `src/arch` names the hypervisor on the boot log and, under the Hyper-V interface, serves the SynIC calls a VMBus core capsule and its channel drivers use. Separately, `arch::guest` gives `process::foreign` the register file of a hosted guest. Every call keeps one path on every target: where there is no SynIC, each VMBus call answers `NoSynic`; part of [Architecture helpers](arch-helpers.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    cpuid[CPUID leaves] -->|classify| guess[first answer]
    pci[PCI device table] -->|refine| answer[PLATFORM line]
    guess -->|refine| answer
    answer -->|Hyper-V interface| synic[SynIC up]
    core[VMBus core capsule] -->|MkHvPost, MkHvRecv| sys[hv_vmbus syscalls]
    drv[channel driver capsule] -->|MkHvSignal, MkHvEvents| sys
    sys -->|hv_vmbus_post| synic
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    class guess,answer,synic,sys ring0
    class core,drv ring3
    class cpuid,pci trusted
```

## Which hypervisor

`report_hypervisor` reads the CPUID hypervisor leaves on x86_64 and does nothing on the other targets, whose firmware describes a virtual machine in the device tree ([`src/arch/report_hypervisor.rs:19-30`](../../src/arch/report_hypervisor.rs#L19-L30 "Report")). The platform baseline calls it once the device table exists ([`src/kernel_core/init/platform/baseline.rs:63`](../../src/kernel_core/init/platform/baseline.rs#L63 "report_hypervisor")).

- `probe::read` is the only code that touches the CPU: CPUID.1:ECX bit 31, then leaf 0x40000000, leaf 0x40000001 when the range reaches it, and leaf 0x40000100 for the real vendor behind a Hyper-V signature ([`src/arch/x86_64/hypervisor/probe.rs:22-42`](../../src/arch/x86_64/hypervisor/probe.rs#L22-L42 "read"), [`src/arch/x86_64/hypervisor/leaves.rs:19-25`](../../src/arch/x86_64/hypervisor/leaves.rs#L19-L25 "AMD")).
- `classify` matches nine twelve-byte signatures, KVM, QEMU TCG, VMware, Hyper-V, VirtualBox, Xen, bhyve, ACRN and Parallels ([`src/arch/x86_64/hypervisor/classify.rs:23-33`](../../src/arch/x86_64/hypervisor/classify.rs#L23-L33 "SIGNATURES")). It sets `hyperv_abi` when leaf 0x40000001 reads `Hv#1`, whatever the vendor ([`src/arch/x86_64/hypervisor/classify.rs:72`](../../src/arch/x86_64/hypervisor/classify.rs#L72 "hyperv_abi")).
- `refine` settles what CPUID leaves open from the PCI table: a VirtualBox device names VirtualBox, and a guest that claimed nothing but carries virtio, Red Hat or Bochs VGA devices is named QEMU TCG ([`src/arch/x86_64/hypervisor/refine.rs:33-51`](../../src/arch/x86_64/hypervisor/refine.rs#L33-L51 "refine")).
- A stored code outside the table reads as `Unknown`, never as bare metal ([`src/arch/x86_64/hypervisor/vendor.rs:52-69`](../../src/arch/x86_64/hypervisor/vendor.rs#L52-L69 "Anything")). Racing first callers compute the same answer and the loser keeps that of the winner ([`src/arch/x86_64/hypervisor/state.rs:39-41`](../../src/arch/x86_64/hypervisor/state.rs#L39-L41 "racing")).

`report` stores the refined answer and prints `[PLATFORM] hypervisor=` with its slug; under the Hyper-V interface it brings the SynIC up, registers the VMBus root with the broker and adds `synic=on`, or `synic=off` with the reason ([`src/arch/x86_64/hypervisor/report.rs:25-47`](../../src/arch/x86_64/hypervisor/report.rs#L25-L47 "report")). Nothing talks to the host until the core capsule does ([`src/arch/x86_64/hypervisor/report.rs:34-36`](../../src/arch/x86_64/hypervisor/report.rs#L34-L36 "SynIC")).

## VMBus through the SynIC

`src/arch/hv.rs` re-exports the VMBus calls and `report_hypervisor` ([`src/arch/hv.rs:30-37`](../../src/arch/hv.rs#L30-L37 "hv_vmbus_ready")), and `src/arch/mod.rs` re-exports all of `hv` ([`src/arch/mod.rs:45`](../../src/arch/mod.rs#L45 "hv")). On x86_64 each call forwards to `arch::x86_64::hypervisor::hv` and maps its errors ([`src/arch/hv_vmbus.rs:68-74`](../../src/arch/hv_vmbus.rs#L68-L74 "imp")); elsewhere each answers `NoSynic`, `None`, `false` or zero ([`src/arch/hv_vmbus.rs:198-208`](../../src/arch/hv_vmbus.rs#L198-L208 "imp")). A SynIC message is 256 bytes and the event flags are 32 words ([`src/arch/hv_vmbus.rs:64-65`](../../src/arch/hv_vmbus.rs#L64-L65 "HV_MESSAGE_BYTES")); a compile-time assert holds both equal to the x86_64 values ([`src/arch/hv_vmbus.rs:72-74`](../../src/arch/hv_vmbus.rs#L72-L74 "assert")).

| Call | What it does | Caller |
|---|---|---|
| `hv_vmbus_ready` | Whether the SynIC is up, so the VMBus core is worth starting ([`src/arch/hv_vmbus.rs:267-268`](../../src/arch/hv_vmbus.rs#L267-L268 "SynIC")) | The VM spawn plan ([`src/userspace/init/spawn_plan/vm/bus.rs:27`](../../src/userspace/init/spawn_plan/vm/bus.rs#L27 "hv_vmbus_ready")) |
| `hv_vmbus_post`, `hv_vmbus_post_channel` | Post a core message or a channel message; `NoSynic` when the SynIC is not up ([`src/arch/hv_vmbus.rs:115-137`](../../src/arch/hv_vmbus.rs#L115-L137 "post")) | `MkHvPost` ([`src/syscall/microkernel/hv_vmbus/messages.rs:51-55`](../../src/syscall/microkernel/hv_vmbus/messages.rs#L51-L55 "hv_vmbus_post")) |
| `hv_vmbus_recv`, `hv_vmbus_recv_channel` | Take one host message into a 256-byte buffer ([`src/arch/hv_vmbus.rs:139-148`](../../src/arch/hv_vmbus.rs#L139-L148 "recv")) | `MkHvRecv` ([`src/syscall/microkernel/hv_vmbus/messages.rs:74-75`](../../src/syscall/microkernel/hv_vmbus/messages.rs#L74-L75 "hv_vmbus_recv")) |
| `hv_vmbus_events`, `hv_vmbus_channel_event` | Event flags for the core, or the flag of one channel ([`src/arch/hv_vmbus.rs:154-156`](../../src/arch/hv_vmbus.rs#L154-L156 "events"), [`src/arch/hv_vmbus.rs:184-186`](../../src/arch/hv_vmbus.rs#L184-L186 "channel_event")) | `MkHvEvents` ([`src/syscall/microkernel/hv_vmbus/events.rs:39-43`](../../src/syscall/microkernel/hv_vmbus/events.rs#L39-L43 "hv_vmbus_events")) |
| `hv_vmbus_signal` | Signal the host on a connection ([`src/arch/hv_vmbus.rs:158-164`](../../src/arch/hv_vmbus.rs#L158-L164 "signal")) | `MkHvSignal` ([`src/syscall/microkernel/hv_vmbus/events.rs:71`](../../src/syscall/microkernel/hv_vmbus/events.rs#L71 "hv_vmbus_signal")) |
| `hv_vmbus_channel_device`, `hv_vmbus_bind` | The device id of a live unbound channel, and giving it a record ([`src/arch/hv_vmbus.rs:166-178`](../../src/arch/hv_vmbus.rs#L166-L178 "device")) | `MkHvChannel` ([`src/syscall/microkernel/hv_vmbus.rs:121-138`](../../src/syscall/microkernel/hv_vmbus.rs#L121-L138 "sys_hv_channel")) |
| `hv_vmbus_retires` | Up to 16 channel records host messages retired ([`src/arch/hv_vmbus.rs:150-152`](../../src/arch/hv_vmbus.rs#L150-L152 "retires")) | `settle_retires` ([`src/syscall/microkernel/hv_vmbus.rs:107-116`](../../src/syscall/microkernel/hv_vmbus.rs#L107-L116 "settle_retires")) |
| `hv_vmbus_released` | Whether the host released a channel record ([`src/arch/hv_vmbus.rs:188-190`](../../src/arch/hv_vmbus.rs#L188-L190 "released")) | The broker VMBus table ([`src/hardware/broker/vmbus.rs:129`](../../src/hardware/broker/vmbus.rs#L129 "hv_vmbus_released")) |

Every VMBus call needs the Driver capability; the core acts on the VMBus root it holds, and a channel driver on its own record ([`src/syscall/microkernel/hv_vmbus.rs:17-27`](../../src/syscall/microkernel/hv_vmbus.rs#L17-L27 "Driver"), [`src/syscall/microkernel/hv_vmbus.rs:81-90`](../../src/syscall/microkernel/hv_vmbus.rs#L81-L90 "device_id")). `HvVmbusError` has nine cases ([`src/arch/hv_vmbus.rs:23-42`](../../src/arch/hv_vmbus.rs#L23-L42 "HvVmbusError")), and the syscall layer maps each to an errno ([`src/syscall/microkernel/hv_vmbus.rs:92-103`](../../src/syscall/microkernel/hv_vmbus.rs#L92-L103 "errno")):

| Error | Errno |
|---|---|
| `NoSynic` | `ERRNO_NODEV` |
| `Refused` | `ERRNO_INVAL` |
| `NotHeld`, `Interface` | `ERRNO_PERM` |
| `NoChannel`, `Unknown` | `ERRNO_NOENT` |
| `Busy` | `ERRNO_AGAIN` |
| `Failed` | `ERRNO_IO` |
| `Bound` | `ERRNO_BUSY` |

## Guest register files

`arch::guest` re-exports the register file of a hosted guest from the x86_64 or aarch64 tree: the entry frame a trapped syscall leaves, the words a supervisor reads and writes, the tick frame and the resume point ([`src/arch/guest.rs:17-35`](../../src/arch/guest.rs#L17-L35 "register")). riscv64 has no guest hosting ([`src/arch/guest.rs:20-21`](../../src/arch/guest.rs#L20-L21 "x86_64")). Only x86_64 exports `FRAME_WORDS` and `TICK_WORDS` ([`src/arch/guest.rs:27`](../../src/arch/guest.rs#L27 "FRAME_WORDS")), which its syscall entry uses ([`src/arch/x86_64/syscall/manager/entry.rs:17`](../../src/arch/x86_64/syscall/manager/entry.rs#L17 "FRAME_WORDS")). The guest trap path, the timer stop and the redirect path are the callers ([`src/process/foreign/trap.rs:20`](../../src/process/foreign/trap.rs#L20 "capture"), [`src/interrupts/isr/timer_trampoline/guest_stop.rs:27`](../../src/interrupts/isr/timer_trampoline/guest_stop.rs#L27 "TickFrame"), [`src/process/redirect/call.rs:85`](../../src/process/redirect/call.rs#L85 "resume")).

## Limits

- Only x86_64 detects a hypervisor or brings up a SynIC ([`src/arch/report_hypervisor.rs:30`](../../src/arch/report_hypervisor.rs#L30 "report_hypervisor")).
- A virtual machine whose signature is not in the table, and whose PCI devices `refine` does not know, is reported as `unknown` ([`src/arch/x86_64/hypervisor/classify.rs:73`](../../src/arch/x86_64/hypervisor/classify.rs#L73 "Unknown")).

## Check it yourself

```sh
cargo test --manifest-path userland/kernel_proofs/Cargo.toml hypervisor_detect
grep -rn "hv_vmbus_" src/syscall src/hardware src/userspace
```
