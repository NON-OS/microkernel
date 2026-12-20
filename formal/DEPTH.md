# Where the proofs stand

Each property of a verified kernel, and how far NØNOS proves it. The
numbers are in [SCOREBOARD.md](SCOREBOARD.md), generated from the built
image; the extracted refinements are listed in
[proof-targets.md](proof-targets.md).

## 1. Property by property

| Property | NØNOS |
|---|---|
| Functional correctness, abstract specification to code | **The capability core only.** There is no whole-kernel specification. The capability core (`src/capabilities/core`) is extracted whole by Aeneas with no axiom; from a `Good` state every call of its `step` refines `Formal.Cap.Step` and leaves a `Good` state, which fresh tables have (`CapCoreReachRefinement.lean`). IPC transfer, send, receive, reply, notification signal and wait, object creation, thread join and leave, and process close refine their steps; a table step composed with `cancel_gone` through `life::run` refines one step too (`run_refines`, E4). The object system calls run through it: `sys_obj_*` call `capabilities::held::run`, which calls the extracted `life::run`. A second check, the class mask of `process/caps`, stays outside the core and its proofs. Elsewhere, `verification/extraction` proves extracted functions one at a time, each a pure decision function with no locks or state. |
| Binary translation validation | **None.** [`verification/ASSUMPTIONS.md:90`](../verification/ASSUMPTIONS.md#L90 "rustc-nightly-2026-01-16") registers `tool:rustc-nightly-2026-01-16`: "The compiler, a nightly, generates what the source says." That one row is the whole binary-level story. Separately, the extraction corpus rests on the opaque `core.sync.atomic.compiler_fence` of Aeneas, which is a Lean axiom outside the standard three ([`verification/extraction/ASSUMPTIONS.md:45`](../verification/extraction/ASSUMPTIONS.md#L45 "compiler_fence"); it reaches ConstantTimeAes, Ct and EdField). |
| Integrity and authority confinement | **For the object system calls.** Through `run_refines`, slot integrity and authority confinement hold of the extracted `life::run` that `sys_obj_*` reach (`run_slot_integrity`, `run_confined`, `run_badge`, `run_label_confined`, `run_obj_integrity`; `CapCoreLifeIntegrityRefinement.lean`, `CapCoreLifeBadgeRefinement.lean`), under `Formal.Cap.Inv` and `IpcInv`. Not proved: the class mask path of `process/caps`, the wake after the core returns, DMA. `formal/` proves W^X and isolation over its own `Step`, which is unrelated to the code. |
| Confidentiality and noninterference | **On the specification, between any separated set of processes and the rest; on the code, the five table calls of `life::run`.** `noninterference` (`formal/Formal/Cap/Noninterference.lean`): two runs from reachable states a separated set `D` sees alike (`View`), in which processes outside `D` take any steps and the members make the same calls in the same order, end in states `D` sees alike. The set is any set of processes that shares no object and no reply link with the rest (`Sep`, `MapSep`, `Owned`), read off the state, not a fixed set of domains. It rests on `local_respect` and `step_consistent` (`StepCons.lean`), the two unwinding conditions. The parts: `table_locality` (`formal/Formal/Cap/TableLocality.lean`, lifted to `life::run` as `run_table_locality`): a step changes the table of a process only when its actor is that process or shares an object with it. `isolated_objects` and `isolated_maps` (`formal/Formal/Cap/Isolation.lean`): objects and mappings private to an isolated set stay. `thread_locality` (`formal/Formal/Cap/ThreadLocality.lean`, lifted as `run_thread_locality`): a step changes what a thread is doing only when a process acting in it is the process of the thread or shares an object with it, when the thread waits on a reply from a thread whose process acts or which ends, or when the thread itself ends; `isolated_threads` states the policy this needs: no shared object, no reply link out of the set, no thread of the set ending. `local_respect` (`formal/Formal/Cap/LocalRespect.lean`): a step taken by a process that is no member of a set `D`, shares no object with a member and has no reply owed to or by a thread of a member keeps everything of `D` (`Kept`: tables, class masks, scheduling maxima, object counts, thread states, inboxes, reply rights, objects and mappings only members hold), with the actor of each step named (`StepBy`). `sep_step`: every step keeps such a set separated; `outside_run_kept`: so no run of outsider steps changes anything of it. The policy is the sharing of objects and reply links, read off the state, not a fixed set of domains. On `life::run` the refinement names the caller as the actor (`run_by`), so local respect holds of the extracted table calls: `run_local_respect` and `run_outside_kept` (`CapCoreLifeActorRefinement.lean`), with `run_sep` keeping the set separated for the next call. The other entries of the core (IPC, create, thread join and leave, close, class mask) are refined with no actor named. `View D s t` (`formal/Formal/Cap/View.lean`) states what a set of processes sees of a state, and `view_out` (`ViewOut.lean`, on `life::run` as `run_view_out`) that a step outside a separated set which takes no free pid of the set leaves it seeing the same; every successful `life::run` is a step of the paired runs: outside the set by `run_paired_left` and `run_paired_right`, by a member through the label `run_refines` names (`run_paired_both`); the other entries of the core (IPC, create, join and leave, close, class mask) are not labelled over the code. Not covered: the allocation channel (each member call is taken in both runs by premise, and an outsider step takes no free pid of the set); timing, scheduling, DMA and multicore are outside the model. |
| System initialisation | **None.** The boot-time spawn plan and the attestation path have tests and per-function proofs (`boot_proofs`, 13 tests; `stark_proofs`, 12 tests), not a theorem about the initial state. |
| WCET | **None.** |
| Multicore | NØNOS runs SMP (`src/smp`). No proof addresses concurrency; `formal/` interleaves atomic steps. The capability path relies on one lock (`process/caps` `MUTATE`) and on SeqCst ordering that no model checks. |
| Time protection | **None.** `extraction/ct` proves two constant-time comparison functions functionally correct, and proves an old pair disagreed. Constant-time behaviour itself is not proved. |
| Scheduler | Not applicable; no scheduler proof. |
| What is assumed | Everything outside `formal/` parameters. `formal/` takes signature verification, revocation, structural manifest checks and the attestation gate as opaque inputs. |
| Size | Ring 0 is 186,747 code lines (x86_64). The phase-5 budget is about 67,000, and the capability/IPC/memory-object core is about 10,000 phys lines. [13-migration-plan.md] |

There is no whole-kernel refinement. NØNOS has a proof toolchain (Lean,
Aeneas, Kani, Verus), a per-function corpus and a refinement of the
capability core that the object system calls run through.

Open, in the order of [formal-depth.md](../docs/roadmap/formal-depth.md):

- SMP: no proof addresses two cores at once.
- DMA and the IOMMU: a model of the broker grants, not of the Rust.
- Boot: a bounded slice of the chain, as a model.
- Binary validation: the compiler is an assumption, stated per theorem.
- WCET and time protection: not proved.

## The rest

- [What the proofs cover, and their limits](depth/limits.md): W^X and the limits of the extraction.
