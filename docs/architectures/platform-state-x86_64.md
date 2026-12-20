# Platform state: x86_64

Part of [platform state](platform-state.md): the state of each x86_64 piece,
in the marks of
[how each claim is marked](platform-state.md#how-each-claim-is-marked).

## x86_64

### SMP bring-up

- **design.** APs start only in a kernel built with `nonos-smp` (`src/kernel_core/init/start_secondary.rs:25-31`). The flake profiles add it ([`tools/nix/config.nix:144`](../../tools/nix/config.nix#L144 "for")), but the Cargo default features do not, and neither do most `mk/` profiles, `nonos-mk-desktop-gui-prod` among them. `nonos-mk-smp-prod` is the make target that has it (`mk/20-build.mk:1247-1250`).
- **design.** CPUs come from the MADT. Types 0 (LAPIC), 9 (x2APIC) and 10 (x2APIC NMI) are parsed (`src/arch/x86_64/acpi/parser/madt/parse.rs:47-59`), and online-capable entries are honoured on MADT revision 5 and later ([`src/arch/x86_64/acpi/hw/madt_cpu.rs:47-52`](../../src/arch/x86_64/acpi/hw/madt_cpu.rs#L47-L52 "processor_usable")).
- **design.** `MAX_CPUS` is 256 ([`src/smp/constants.rs:20`](../../src/smp/constants.rs#L20 "MAX_CPUS")). Entries past it are counted `over_limit` and logged, not started.
- **design.** APs start one at a time. Each gets INIT, then STARTUP twice, then 1000 ms to enter and 1000 ms to come online (`src/smp/init/ap_unit.rs:42-45`). At 64 CPUs a healthy boot pays 63 serial handshakes. A boot where every AP is dead pays up to 63 × 2 s.
- **design.** One trampoline context slot at `0x8000` is rewritten for each AP ([`src/smp/mod.rs:26-54`](../../src/smp/mod.rs#L26-L54 "boot_claim")). An AP that is late and was not parked (the result of the parking INIT is dropped, [`src/smp/mod.rs:26`](../../src/smp/mod.rs#L26 "boot_claim")) can read the stack and CPU number of the next AP before its `boot_claim` CAS ([`src/smp/ap/entry.rs:41`](../../src/smp/ap/entry.rs#L41 "boot_claim")).
- **design.** A failed stack allocation or trampoline write for one AP is swallowed by `unwrap_or(false)` and not logged ([`src/smp/mod.rs:26`](../../src/smp/mod.rs#L26 "boot_claim")).
- **design.** AP kernel stacks are 64 KiB, back to back, with no guard page between them ([`src/smp/init/stack.rs:25-35`](../../src/smp/init/stack.rs#L25-L35 "allocate")).
- **booted (QEMU q35 TCG `-cpu max`, forced with `nonos-smp-park-proof` and `nonos-smp-stuck-proof`).** An AP that misses its online deadline is asked to park, parks at the next checkpoint of `bring_up`, where it holds no lock, and only then is reset by INIT and set `Offline` (`src/smp/init/ap_unit.rs`, `src/smp/ap/park.rs`). At `-smp 4` and `-smp 64` CPU 1 printed `[SMP] cpu 1 abandoned at bring-up: missed its online deadline; parked and reset by INIT`, the rest came online, and no later round targeted it. An AP that does not park within 100 ms stays `Starting` and a shootdown target: at `-smp 4` CPU 1 printed `stuck at bring-up` and the next kernel shootdown waited for it and stopped the machine at its 2 s deadline, as designed. Before this, such an AP ran kernel code unflushed. [Shootdown](#tlb-shootdown) has the targeting.
- **booted, QEMU q35 TCG `-cpu max`, 24 October 2026.** `microkernel-capsules` with `nonos-smp`, at and again with the shootdown and park changes: `-smp 1` reports `UP`; `-smp 2`, 4, 16 and 64 report `[SMP-PROOF] cpu_count=N PASS` with every AP online (`answered=63 online=64`). No run has a FATAL, PANIC, #GP or #PF line, and the first userland spawn comes at the same uptime with and without the changes (5004 to 5012 at up to 4 CPUs, 6007 to 6010 at 16, 14031 to 14032 at 64). The boot matrix also has `q35-smp2`, `q35-smp4`, `q35-smp8`, `i440fx-smp4` and `q35-iommu-smp4` cells ([`scripts/bootmatrix/cells.py:28-41`](../../scripts/bootmatrix/cells.py#L28-L41 "CELLS")), held to the same line; that workflow runs daily and is not a merge gate.

### Per-CPU data

- **design.** `PERCPU_DATA` is a static array of 256 blocks of 4 KiB, indexed by logical CPU number. GS_BASE points at the block in kernel mode ([`src/smp/percpu/operations/storage.rs:23`](../../src/smp/percpu/operations/storage.rs#L23 "PERCPU_DATA"), [`src/arch/percpu_base.rs:32-42`](../../src/arch/percpu_base.rs#L32-L42 "set")). Fixed offsets are asserted at build time ([`src/smp/percpu/layout.rs:33-42`](../../src/smp/percpu/layout.rs#L33-L42 "_")).
- **design.** `cpu_id()` on x86_64 does not read GS. It runs CPUID for the APIC id, then scans the CPU table linearly ([`src/arch/x86_64/gdt/fs_gs.rs:119-124`](../../src/arch/x86_64/gdt/fs_gs.rs#L119-L124 "swapgs"), [`src/smp/cpu.rs:28-30`](../../src/smp/cpu.rs#L28-L30 "apic_to_cpu_id")). The reason is documented: several vectors still enter from user mode without `swapgs` ([`src/smp/cpu_id.rs:27-46`](../../src/smp/cpu_id.rs#L27-L46 "swapgs")). The cost is a CPUID, a VM exit under KVM, plus O(n) work on the syscall, tick and switch paths, and it grows with core count. There is no GS-relative reader in the tree.
- **design.** Every per-CPU table is indexed by logical number, not APIC id, so sparse APIC ids are fine. The exception is the no-MADT fallback, which assumes dense ids `0..n` ([`src/arch/x86_64/gdt/fs_gs.rs:119-121`](../../src/arch/x86_64/gdt/fs_gs.rs#L119-L121 "swapgs")).
- **design.** The probe keeps only the list of secondaries to start (`src/smp/topology/detection/state.rs`). No NUMA node or cache-sharing record exists, and no kernel code asks which node or cache a CPU shares.

### APIC and x2APIC

- **design.** x2APIC is entered only when firmware already set EXTD, or when the CPU has x2APIC and the MADT names an id above `0xFE` ([`src/sys/apic/local/x2apic.rs:46-60`](../../src/sys/apic/local/x2apic.rs#L46-L60 "detect_mode")). APs copy the boot CPU mode. With x2APIC the ICR is MSR `0x830`. With xAPIC it is MMIO, with a 100 ms idle wait, and destinations above `0xFE` are refused ([`src/arch/x86_64/interrupt/apic/plan.rs:85-91`](../../src/arch/x86_64/interrupt/apic/plan.rs#L85-L91 "fn")). Every IPI uses physical destination mode.
- **design.** Device interrupt destinations are held to `0xFE` or below (`src/arch/x86_64/interrupt/apic/irq_dest.rs`). Interrupts on a machine with CPUs above `0xFE` all land on CPUs with low ids. That is correct, but it is not spread.

### TLB shootdown

- **design.** One round runs at a time under `SHOOTDOWN_LOCK`, with interrupts masked. The request is a single global VA, page count and ack counter. Targets are every online or starting CPU for a kernel mapping, or the online CPUs whose `active_asid` matches for a user mapping; a starting target gets no vector and serves its own mark. Each target gets a pending flag and vector `0x40` ([`src/memory/paging/manager/shootdown/request.rs:45-48`](../../src/memory/paging/manager/shootdown/request.rs#L45-L48 "SHOOTDOWN_LOCK"), `select.rs:25-65`, `send.rs:32-50`).
- **design.** The handler runs `invlpg` per page, or the full flush when the page count is 0, then acks (`handle.rs:60-75`). The full flush (`src/arch/paging/tlb.rs`, `invalidate_all`) clears CR4.PGE and sets it back with interrupts masked, then rewrites CR3, so GLOBAL kernel entries go too. Pending rounds are also served from the NMI path, from `lock_responsive` and from usercopy every 64 KiB.
- **design.** At 50 ms the CPUs still pending get an NMI. At 2000 ms the machine stops (`wait.rs:34-64`). A failed `send_ipi` is dropped and recovered only by that 50 ms NMI (`send.rs:48`).
- **design.** PCID and INVPCID are detected but never enabled. `enable_pcid` is reached only from `process::address_space::init`, which nothing calls ([`src/process/address_space/pcid.rs:34-39`](../../src/process/address_space/pcid.rs#L34-L39 "enable_pcid")). Every CR3 write therefore flushes every non-GLOBAL entry, which is every user entry, and that is the only reason the `active_asid` filter is sound; CR4.PGE (below) keeps only kernel entries across it. A CPU that switched away from an address space holds no tagged entries for it. Turning PCID on without changing target selection would make shootdown unsound.
- **booted.** Kernel PTEs carry GLOBAL ([`src/memory/mmu/mmu/protect/per_cpu.rs:35`](../../src/memory/mmu/mmu/protect/per_cpu.rs#L35 "matches_boot")), and no user PTE does: the only GLOBAL mappings are that, the IOAPIC and xAPIC windows and the kernel layout sections (by audit, not enforced by the encoder). The kernel now sets CR4.PGE itself on every CPU where CPUID leaf 1 offers it, in the same bring-up that sets SMEP, SMAP and UMIP (`src/memory/mmu/mmu/protect/cr4/pge.rs`), reports it as a read-back in `ProtectionFlags::pge_enabled`, and an AP whose `pge=` differs from the boot CPU fails `matches_boot` (`protect/per_cpu.rs`). Booted under OVMF at `-smp 1`, 2, 4, 16 and 64: every `[CPU-PROT]` line reads `pge=1`, every AP online, no FATAL. `nonos-smp-pge-proof`, a boot proof in no profile, sets PGE on the boot CPU alone before the kernel looks, as firmware may (`[PGE-PROOF] boot cpu pge forced before handoff, was=0 now=1`); at `-smp 4` and 64 every CPU still ends `pge=1`. `shootdown_proofs` takes PGE per CPU (off, boot CPU only, every CPU): a full flush that is a bare CR3 write leaves the stale entry wherever PGE is set (mutant, caught for both), and the toggling flush holds for all three. Not booted: a full-flush round (`pages=0`). The trace boots sent only 1- and 16-page rounds, so the toggle runs in the host model, not yet in a booted shootdown.
- **host-tested and booted.** `userland/shootdown_proofs` searches every interleaving of one round with the CPUs it must reach and the APs that come up, park or are abandoned during it: every configuration up to 4 CPUs, 5 CPUs for the kernel rules, the park path up to 3. Seven mutants are each caught. With `nonos-shootdown-trace`, the bring-up of each AP at `-smp 64` sent 8 kernel rounds, each reaching every other online CPU but the abandoned CPU 1 (target set `…FD`), and each returned with every acknowledgement. No boot in this set made a user-address-space round, so the asid filter is not booted, and no host test covers it.

### Scheduler

- **design.** There is one machine-wide run queue, `PID_RUN_QUEUE`, a `Mutex<VecDeque<u32>>` ([`src/process/scheduler/dispatch/run_queue.rs:39-93`](../../src/process/scheduler/dispatch/run_queue.rs#L39-L93 "PID_RUN_QUEUE")). It has five strict priority bands, with round robin by pid inside a band. There are no per-CPU queues, no balancing, no affinity and no aging. A band holding more ready work than there are CPUs starves the bands below it. The tick preempts only user mode. [Scheduler and SMP](../kernel/scheduler-and-smp.md) has the detail.
- **host-tested.** `band_choice` alone is compiled into `kernel_proofs` (`userland/kernel_proofs/src/sched_pick/mod.rs`). No fairness property is stated or tested anywhere.
- At 64 CPUs every pick, wake and sleep takes the same lock. It will be the first scaling wall after `cpu_id()`.

### NUMA

- **design.** SRAT types 0, 1, 2, 3 and 5, SLIT and HMAT are parsed (`src/arch/x86_64/acpi/parser/other/srat.rs`, `slit_matrix.rs`, `hmat_load.rs`). The only consumer is the device-domain lookup in `src/hardware/broker/acpi/numa_store.rs`.
- **absent.** Node-aware memory allocation and node-aware scheduling. `CpuDescriptor.numa_node` is always 0 (`src/smp/types.rs:55`).

### CPU protection features

| Feature | Detected | Boot CPU | APs | Mark |
|---|---|---|---|---|
| NX | yes | EFER.NXE; boot stops without it | trampoline sets it | design |
| SMEP, SMAP, UMIP | [`src/memory/mmu/mmu/protect/cpuid.rs:39-48`](../../src/memory/mmu/mmu/protect/cpuid.rs#L39-L48 "supported") | CR4, `protect/cr4.rs:32-51` | set again; an AP that differs runs no user code (`src/smp/ap/user_setup.rs:41-58`) | design |
| WP | n/a | CR0 | n/a | design |
| PCID, INVPCID | yes | never enabled (see shootdown) | n/a | design |
| FSGSBASE | yes | never enabled | n/a | design |
| CET shadow stack, IBT | yes | no CR4.CET, no `S_CET` or `U_CET` write | n/a | design |
| PKU | yes | never enabled | n/a | design |
| PKS | absent | | | absent |

Usercopy does not run inside a STAC and CLAC window. It walks the user page table in software and copies through the direct map ([`src/usercopy/direct.rs:25-44`](../../src/usercopy/direct.rs#L25-L44 "copy_from_user_directmap")), so SMAP is never relaxed for a copy. `with_user_access` exists, but it is gated on CPUID rather than on CR4 ([`src/arch/user_access/scope.rs:26-55`](../../src/arch/user_access/scope.rs#L26-L55 "with_user_access")).
