# Platform state: CPU architectures, many cores, GPU

Where NONOS stands on x86_64 SMP, on aarch64, and on a real GPU path, read from the code on `main` at (24 October 2026), and the order the work goes in.

## How each claim is marked

| Mark | Meaning |
|---|---|
| **booted** | seen in a QEMU serial log; the page names the log |
| **host-tested** | a proof crate or host test exercises it; nothing has booted it |
| **design** | the code exists and reads as described, but no boot and no test exercises it |
| **absent** | no code |
| **hardware-verified** | seen on a named real machine |

Nothing on these pages is booted yet. The SMP soak runs in [the plan](#plan) are what move x86_64 lines to booted. The one hardware report NONOS has is the Gemini Lake laptop in [x86_64](x86_64.md#on-real-hardware). It is single-socket and says nothing about core count, NUMA or the GPU.

## Parts

- [x86_64: SMP, per-CPU data, the APIC, TLB shootdown, the scheduler, NUMA and CPU protection](platform-state-x86_64.md)
- [aarch64: what boots in QEMU virt, the pieces for real boards, and what is not there](platform-state-aarch64.md)
- [GPU: what exists, and what a real GPU path needs](platform-state-gpu.md)

## Plan

In the order the project set. Each step names its proof.

1. **x86_64 SMP at high core counts.**
   - Done: shootdown targets `Starting` CPUs ([select.rs](../../src/memory/paging/manager/shootdown/select.rs#L27 "select")); an AP past its online deadline is parked cooperatively and only then reset ([park.rs](../../src/smp/init/ap_unit/park.rs#L26 "Starting")); `shootdown_proofs` ([Cargo.toml](../../userland/shootdown_proofs/Cargo.toml#L8 "shootdown_proofs")) with its mutants; boots at `-smp 1`, 2, 4, 16 and 64 with every AP online and no FATAL (above).
   - Done: CR4.PGE set on every CPU ([pge.rs](../../src/memory/mmu/mmu/protect/cr4/pge.rs#L40 "CR4_PGE")) and checked equal to that of the boot CPU; the full flush toggles it ([TLB shootdown](platform-state-x86_64.md#tlb-shootdown)). Open: a booted full-flush round.
   - Give each AP its own trampoline slot. Log every AP setup failure, and put a guard page between AP stacks.
   - Make `cpu_id()` O(1).
   - State the fairness property of the scheduler, then test it.
   - A user-address-space shootdown in a boot and in a host test, for the asid filter.
2. **aarch64 to a booted desktop on QEMU virt.**
   - The aarch64 loader.
   - `driver-virtio-input` in the arm desktop profile.
   - The `core` cell back in CI, and an `-smp 4` cell and an `iommu=smmuv3` cell.
   - Then the real-board path documented against a Pi 5 with EDK2.
3. **The GPU capsule.** virtio-gpu 3D contexts with a fuzzed virgl validator, then Intel modeset booted on hardware, every lane booted with the IOMMU enforcing.

## See also

- [x86_64](x86_64.md)
- [aarch64](aarch64.md)
- [Scheduler and SMP](../kernel/scheduler-and-smp.md)
- [IOMMU](../kernel/iommu.md)
- [Hardware support matrix](../hardware/MATRIX.md)
