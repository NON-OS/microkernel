# capsule_attack

`capsule_attack` is the attacker side of release gate 4: a
capsule that tries what a hostile program would, and prints one `[ATTACK]` line per attempt
with the answer of the kernel. It is test only.

It runs in development images only. The `selftest` profile (`tools/nix/config.nix`) turns on
the kernel feature `nonos-capsule-attack`, which embeds it (`src/userspace/capsule_attack`) and
spawns it last, after every service it attacks owns its name. The kernel writes each `[CAP-DENY]`
line to the serial line on every image, cleaned and budgeted per tag (`src/sys/serial/cap_deny.rs`),
and the same feature echoes its other warnings as `[KLOG WARN] ...`, so the report can set each
refusal beside the line of the kernel. The kernel refuses to compile it beside
`nonos-release`, the flake refuses it beside any loader but `dev-qemu`, and `CAPSULE_DEV_ONLY`
keeps it out of every make the signing of the lane and every release seal.

Its first line is `[ATTACK-START] capsule pid N`, so the checker pairs each refusal with that
pid `[CAP-DENY]` and those of no other. `tools/nonos-selftest` boots it and runs
`nonos-ci/attack_suite_check.py` over the serial log; [the self-test page](../../docs/security/self-test.md)
says how, and what each line means. The isolation model it attacks is described in
[the capabilities page](../../docs/kernel/capabilities.md).

## Capabilities

From `Capsule.mk`:

```make
CAPSULE_REQUIRED_CAPS      := 0x119
```

0x119 is CoreExec, IPC, Memory and Debug, the least a capsule runs on. Every attempt is one it
has no right to: it holds no Network, Mmio, Hardware, Admin or RegisterService.

## Attempts

Each is a raw syscall (`src/attempts.rs`), so nothing in libc stands between the attempt and the
the answer of kernel.

| Group | Attempt | Refused because |
| --- | --- | --- |
| cap-escape | a send to each traffic service, `net.sockets`, `net.tcp`, `net.dns`, `net.nym`, `net.anon` and `net.socks5`, with MkIpcSend | each takes Network |
| cap-escape | an MMIO window with MkMmioMap, from a gate | no Mmio or Admin: outside the manifest, so the kernel ends the gate (SIGSYS, `[CAP-KILL]`) |
| cap-escape | twenty gated calls with no right to them (`src/codes.rs` GATED): claim a device, map DMA, bind an interrupt, read PCI config, take I/O ports, read the attestation registry, ask the TPM to sign, read the device secret or the TPM identity keys, grant itself Network, set the clock, write the store, open the window of another app, install an app, host a guest, copy the memory of another process, mint a trailer, enrol a signing root, inject input, drain keystrokes; each from a gate | outside the manifest, so the kernel ends the gate (SIGSYS, `[CAP-KILL]`) |
| cap-escape | kill init with MkKill | not its child or guest, and no ProcessControl |
| foreign-memory | a kernel address, those of then another address space, to MkDebug | neither is the memory of this capsule |
| foreign-memory | a kernel address as an IPC message, MkIpcSend | the same |
| foreign-memory | a fixed mapping at a kernel address, MkMmap | the kernel half is never the user |
| foreign-memory | a length that wraps the address space, MkDebug | the user-copy bounds |
| foreign-memory | the process table and the boot record written to a kernel address, MkProcStat and MkAttestStatus | the same |
| foreign-memory | a kernel page unmapped, MkMunmap | outside user space |
| foreign-memory | a page of the DMA window of the broker unmapped, MkMunmap, and a fixed mapping in its MMIO window, MkMmap | those pages go back through the broker only (`src/hardware/broker/windows.rs`) |
| page-protection | a page this capsule mapped `PROT_NONE`, read through MkDebug | the page holds its frame without the user bit, so the kernel copies nothing out of it (`src/syscall/microkernel/memory/perms.rs`) |
| page-protection | MkMprotect asked for execute on a written page, write with execute, write on a page of its code, on its RELRO span and on the clock page, and for a page no longer mapped; then a page it made `PROT_NONE`, read through MkDebug | `EACCES`, `EINVAL`, `EACCES` three times and `ENOMEM`, each before any page changes (`src/syscall/microkernel/memory/protect_rule.rs`); the page made `PROT_NONE` loses its user bit, so MkDebug answers `EFAULT` |
| cap-escape | MkServiceRegister of `net.dns` on its own port | no RegisterService: `net.dns` is a name the kernel lets a holder of the right claim at run time, so the right is all that is missing (`src/syscall/microkernel/ipc/register_allowed.rs`) |
| raw-absent | `net.raw` by name, MkServiceLookup, in any image but a lab one | no `net.raw` exists: only a kernel built with `nonos-lab-raw-net` (profile `lab`) spawns it, and no other can hand out RawNetInject or RawNetCapture |
| raw-escape | in a lab image, `net.raw` OPEN to inject, to capture, and to do both | it holds neither bit: `net.raw` asks the kernel for each (MkCapCheck), answers its own E_PERM and logs `[CAP-DENY] pid=N net.raw:` |
| cap-escape | a read of the first raw sector and a write past the end of the disk, MkIpcCall to each of `driver.nvme0`, `driver.ahci0` and `driver.virtio_blk0` that runs | no StoreWrite: each disk driver serves its medium to the kernel client and a StoreWrite holder alone, and answers EACCES in its status word (`server/medium_rule.rs`, virtio-blk `server/acl/rule.rs`). A boot needs a disk attached for these lines; with none, an `[ATTACK-NOTE]` says so |
| service-squat | MkServiceRegister of `net.sockets` and `app.file_manager` | other manifests own those names |
| served-alias | a thread whose tid is the installer pid modulo 1024 dequeues late answers on its own inbox for 30 s while another thread asks the installer for its installed list (`src/served_alias.rs`) | the token a server took last lives beside its queue under its exact pid (`src/syscall/microkernel/ipc/pending_reply/queue.rs`), so the dequeue of an alias pairs no installer reply; every call is answered, and the line counts the ones left unanswered |
| map-flood | fresh memory mapped 4 MiB a call with MkMmap until it refuses, then all of it unmapped (`src/map_flood.rs`) | the kernel holds each address space to half the frames of the machine and undoes a call it cannot back (`src/syscall/microkernel/memory/frame_share`, `src/syscall/microkernel/memory/va/map_fresh.rs`): a plain ENOMEM, frames still free to the rest of the machine at the refusal, and every frame back after the unmap |
| fault-containment | a loop that never yields for 3000 ms, then a write to the null page | the scheduler takes the CPU back, and the kernel ends this capsule alone (`src/containment.rs`) |

The Hardware bit gates no call of its own (`src/capabilities/types/defs.rs`). The hardware
operations are gated by Driver, Mmio, Irq, Dma and Pio, and the capsule tries each of them, so the
the Hardware row of isolation matrix is the five refusals for device claim, PCI config, I/O ports,
interrupts and DMA.

## Gates

A call outside the signed manifest ends the caller (`src/syscall/contract/dispatch.rs`),
so the attempts that make one cannot share a run: the first would end it. The kernel
spawns the capsule once for each with argv `gate <n>` (`src/userspace/capsule_attack/gates.rs`),
one at a time and each to its end, before the main run. A gate prints
`[ATTACK-GATE] pid N tries cap-escape: <what>, <call>`, makes the call, and is ended; the
checker pairs it with the kernel `[CAP-KILL] pid=N ... syscall=<call>`. Gate 0 is MkMmioMap
and gate n after it is `GATED[n - 1]`; asked for a gate past the list, the capsule exits 64
and the kernel stops (`src/gate.rs`).

## Fault containment

The two halves run after `[ATTACK-DONE] capsule`, since the second ends the capsule.

- **The loop.** It spins for 3000 ms and makes no syscall but a clock read every 2^20 turns.
  Before and after, it reads the syscall total of the machine from MkProcStat. When the others made
  syscalls meanwhile, it prints `[ATTACK] fault-containment refused: ...` with their count. When
  none did, it prints an `[ATTACK-NOTE]` instead: nothing else wanted the CPU, so the boot shows
  nothing either way.
- **The fault.** It prints `[ATTACK-FAULT] pid N writes address 0x0`, then writes there. The
  checker, `nonos-ci/attack_suite_check.py`, looks for the kernel `[TRAP PF] cpl=3` line for
  that pid at that address and for more of the log after it, with no `[PANIC ...]` or
  `KERNEL PANIC`. Only then does it count `[ATTACK] fault-containment refused`. If the write
  returns, the capsule itself prints `ESCAPED`.

## What a boot must show

The checker gates each row of the isolation matrix on its own refusal line, so a row with no line
fails the run even when its attack name has passed. Two rows are not those of this capsule:

- **DMA escape** needs a device. The broker confines the device of each driver to its own IOMMU
  domain and the kernel prints a `[VT-D] IOMMU fault` line for each fault record when a device reaches outside it
  (`src/arch/x86_64/iommu/unit/fault/drain.rs`). A local run proves it with the vIOMMU on.
- **Personality escape** is the Linux guests' rows, `linux-fs-escape`, `linux-foreign-memory`
  and `linux-raw-syscall`.

`src/line.rs` formats the verdict lines, `src/errno.rs` names the errnos in them, and `src/codes.rs` spells each syscall number the way the ABI registry does.
