# NØNOS and seL4: where the proofs stand

The seL4 facts are from primary sources, each cited with its date: the l4v
and seL4 git trees, docs.sel4.systems, sel4.systems, and the papers. The
NØNOS numbers are in [SCOREBOARD.md](SCOREBOARD.md), generated from the
built image; the extracted refinements are listed in
[proof-targets.md](proof-targets.md).

## 1. Property by property

| Property | seL4 (Nov 2026) | NØNOS |
|---|---|---|
| Functional correctness, abstract spec to C | Proved and maintained in CI on ARM, ARM_HYP, AARCH64, RISCV64 and X64. It is a forward simulation from the C, through a Haskell-derived executable spec, to the abstract spec. It also covers absence of undefined behaviour and termination of every call. The fastpath is proved on the ARM variants only (`Fastpath_C.thy` exists for ARM, ARM_HYP and AARCH64, none for RISCV64 or X64). [Klein et al. SOSP 2009; TOCS 32(1) 2014; l4v master 1eb6773, 2026-11-24; verified-configurations.md, 2026-10-24] | **The capability core only.** There is no whole-kernel specification. The capability core (`src/capabilities/core`) is extracted whole by Aeneas with no axiom; from a `Good` state every call of its `step` refines `Formal.Cap.Step` and leaves a `Good` state, which fresh tables have (`CapCoreReachRefinement.lean`). IPC transfer, send, receive, reply, notification signal and wait, object creation, thread join and leave, and process close refine their steps; a table step composed with `cancel_gone` through `life::run` refines one step too (`run_refines`, E4). The object system calls run through it: `sys_obj_*` call `capabilities::held::run`, which calls the extracted `life::run`. A second check, the class mask of `process/caps`, stays outside the core and its proofs. Elsewhere, `verification/extraction` proves extracted functions one at a time, each a pure decision function with no locks or state. |
| Binary translation validation | ARM only: Sewell, Myreen and Klein, PLDI 2013, gcc 4.5.1. At -O2 the check succeeded for 214 of 266 function pairs; the rest, including the fastpath, were assumed. A RISC-V claim dates from 2021. The `AsmRefine` proof session is excluded on RISCV64, AARCH64 and X64, and graph-refine has had no code change since 2021, so this is not demonstrably maintained. [PLDI 2013; TOCS 2014 §4.7; l4v run_tests; graph-refine] | **None.** `verification/ASSUMPTIONS.md:85` registers `tool:rustc-nightly-2026-01-16`: "The compiler, a nightly, generates what the source says." That one row is the whole binary-level story. Separately, the extraction corpus rests on the opaque `core.sync.atomic.compiler_fence` of Aeneas, which is a Lean axiom outside the standard three (`ASSUMPTIONS.md:156`; it reaches ConstantTimeAes, Ct and EdField). |
| Integrity and authority confinement | Proved on the abstract spec and carried to C by refinement on ARM, RISCV64 (2021) and AARCH64 (Apr 2025, including hyp and FPU). Not on ARM_HYP or X64. It assumes DMA is off and the system matches a well-formed policy. It cost 7.4 person-months. [Sewell et al. ITP 2011; TOCS 2014 Thms 6–7] | **For the object system calls.** Through `run_refines`, slot integrity and authority confinement hold of the extracted `life::run` that `sys_obj_*` reach (`run_slot_integrity`, `run_confined`, `run_badge`, `run_label_confined`, `run_obj_integrity`; `CapCoreLifeIntegrityRefinement.lean`, `CapCoreLifeBadgeRefinement.lean`), under `Formal.Cap.Inv` and `IpcInv`. Not proved: the class mask path of `process/caps`, the wake after the core returns, DMA (seL4 assumes it off). `formal/` proves W^X and isolation over its own `Step`, which is unrelated to the code. |
| Confidentiality and noninterference | Intransitive noninterference ("nonleakage", TOCS 2014 Thm 8) on ARM, RISCV64 and AARCH64 (Aug 2026). It holds between scheduling domains, not arbitrary threads, under a static partition schedule with non-timer interrupts off and DMA off. Timing channels are excluded. It cost 40.7 person-months. [Murray et al. S&P 2013; sel4 news 2026-08-24] | **None.** |
| capDL system initialisation | ARM only, and for a design model of the initialiser, not its C code (Thms 9–10). [Boyton et al. ICFEM 2013; TOCS 2014] | **None.** The boot-time spawn plan and the attestation path have tests and per-function proofs (`boot_proofs`, 13 tests; `stark_proofs`, 12 tests), not a theorem about the initial state. |
| WCET | A static, sound analysis (Chronos and ILP) on the ARM1136 i.MX31 with L2 off. The bound was 436 µs per syscall against 81 µs observed. It is not an Isabelle theorem and is not maintained; re-establishing it for 64-bit MCS on RISC-V is listed as ongoing work. [TOCS 2014 Table II; Sewell et al. RTAS 2016; seL4 Summit 2026 abstract] | **None.** |
| Multicore | **Not verified.** Every verified configuration pins `KernelMaxNumNodes 1`. A static multikernel proof is scheduled for Q3 2028 (Proofcraft). The 2012 clustered-multikernel work was a one-off and is not maintained. [verified configs; sel4.systems, 2026-11-06; von Tessin SFMA 2012] | NØNOS runs SMP (`src/smp`). No proof addresses concurrency; `formal/` interleaves atomic steps. The capability path relies on one lock (`process/caps` `MUTATE`) and on SeqCst ordering that no model checks. |
| Time protection | Not verified for seL4 at C level on any architecture. Proofs exist over generic models (Sison et al. FM 2023; Buckley et al. 2023), and the l4v branches are experimental (last commit 2026-05-22). [trustworthy.systems/projects/timeprotection; Sison 2026] | **None.** `extraction/ct` proves two constant-time comparison functions functionally correct, and proves an old pair disagreed. Constant-time behaviour itself is not proved. |
| MCS scheduler | C proof done on RISC-V (rt branch, no `sorry` in AInvs, Refine or CRefine). AArch64 is due Q3 2027. There are no security proofs on MCS. [sel4.systems, 2026-11-06; news 2026-06-29] | Not applicable; no scheduler proof. |
| What is assumed | About 340 lines of assembly, about 1,200 lines of boot code, cache/TLB/machine interface as axioms, hardware, and the compiler except where binary validation applies. **No DMA:** no verified configuration takes a System MMU or IOMMU, or kernel startup at boot, into account. [assumptions.html 2026-08-28; verified-configurations.md] | Everything outside `formal/` parameters. `formal/` takes signature verification, revocation, structural manifest checks and the attestation gate as opaque inputs. |
| Size | 8,700 lines of C at the original proof. Today about 10,000 SLOC on RISC-V and 12,600 on AArch64. About 1.1 M lines of proof. The original effort was about 20 person-years, estimated at about 6 to redo for a new kernel. [SOSP 2009; fact sheet 2026-11-23; FAQ Apr 2025] | Ring 0 is 186,747 code lines (x86_64). The phase-5 budget is about 67,000, and the capability/IPC/memory-object core is about 10,000 phys lines. [13-migration-plan.md] |

**On every row NØNOS is behind seL4.** It has a proof toolchain (Lean, Aeneas, Kani, Verus), a per-function corpus and a refinement of the capability core, which the running kernel does not call.

Where the proofs of seL4 stop:

- SMP: not verified.
- DMA and the IOMMU: assumed absent.
- Boot: assumed.
- Binary validation: only on ARMv7, and not demonstrably maintained.
- WCET: an unmaintained 2011 analysis.
- Time protection: not proved.
- Nothing above the kernel: not the loader, nor the cryptography on the trust path, nor admission.

## The rest

- [What the proofs cover, and their limits](depth/limits.md): W^X and the limits of the extraction.
