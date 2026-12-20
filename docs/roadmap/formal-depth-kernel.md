# Formal verification: the kernel milestones M1 to M4

The milestones that cover the trusted core: its spec, refinement, separation between capsules and SMP.

## M1. Abstract spec of the trusted core

The abstract spec covers capabilities, IPC, memory objects and scheduling, together with its security invariants.

**M1a: capabilities.** Proved: `formal/Formal/Cap`.

M1b to M1d extend `Formal/Cap` to:

- endpoints, send/receive/call/reply with badges;
- notifications;
- MemoryObject, AddressSpace and `as_map`;
- threads and band scheduling.

Theorems:

- `Inv P s` is preserved by every `Step`.
- `as_isolation`: a user frame is mapped into an address space only through a MemoryObject capability whose holder could map it.
- `ipc_badge_auth`: a received badge was minted by the holder of the unbadged parent. Proved in `Formal/Cap/Badge.lean` for every reachable state: the derivation links of every capability, badged or not, reach, through capabilities to the same object with the same badge, one whose parent is unbadged or absent.
- `sched_priority_bound`: the band of a thread never exceeds the maximum of its setter.

Size: 1 to 1.5 person-years.

## M2. Whole-core refinement, Rust to spec

**Prerequisite.** The phase-3 core is written as one pure module, `step(&mut CapState, Call) -> Result`, with no lock, atomic or allocation inside, loop-explicit and closure-free. Aeneas then extracts the whole core, not a sample of functions.

Theorems:

- `core_refines`: for every reachable extracted state `c`, every call, and `R c a`, `extracted.step c call = ok c'` implies `∃ a', Step P a a' ∧ R c' a'`. An error result implies that `a` is unchanged and that the precondition of the spec fails.
- `core_total`: `extracted.step` never returns `fail` or `div`. This rules out panics, overflows and nontermination, because Aeneas makes those explicit.
- The shell: the lock around `step` is the only writer of `CapState`. This is a Kani/syntactic check plus a linearizability lemma under the single lock.

Size: 3 to 5 person-years. Published refinement layers for a C kernel took about 11 person-years. Ownership in Rust removes the heap-typing half of that, and Aeneas removes the C semantics.

Honest limit: this proves the core, not the kernel. The kernel around it (APIC, IOMMU drivers, SMP bring-up, ACPI) stays trusted behind named interface hypotheses, as `13-migration-plan.md` already says.

## M3. Integrity, authority confinement and noninterference across capsules

Integrity and authority confinement:

- `integrity`: every step by subject `p` changes only objects that `pas p` permits. Proved in `Formal/Cap/Integrity.lean` for capability slots, notification words, thread levels, memory objects and mappings (`slot_integrity`, `obj_integrity`, `maps_integrity`): a step that changes one of them at an existing object was made possible by a running process holding a capability to it; `mem_seal` may also remove a writable mapping of the sealed object from any address space. Open: the acting process named per call.
- `authority_confinement`: the authority graph stays within the policy closure. Proved in `Formal/Cap/Confine.lean` for existing objects and in `Formal/Cap/Label.lean` (`label_confinement`) for new ones too, under a policy over labels with each new object labelled by its one holder (`fresh_unique`).

Both are proved on `Formal.Cap.Step` and carried to Rust through M2.

Noninterference:

- `nonleakage`: for two states equivalent at domain `d`, after a step by any domain they are still equivalent at `d`. This uses unwinding over the flows of the policy.

Assumptions: a static domain schedule, plus the device interrupts and DMA conditions that M6 discharges.

Size: integrity 0.7 to 1 person-years; noninterference 3 to 4 person-years.

## M4. SMP

No verified kernel has an SMP proof. The NØNOS core single-lock design makes a proof tractable.

Theorems:

1. `lock_linearizable`: under a memory model, every concurrent execution of the core is equivalent to some sequential `Step` sequence. Use RC11 or a Lean x86-TSO/ARMv8 model.
2. The lock-free read path (`authority::snapshot`, the epoch check in `resolver`) refines an atomic read: no call is decided on a token older than a completed revoke. This is argued in a comment in `process/caps/authority.rs`.
3. TLB shootdown: after an unmap returns, no core translates the unmapped page.

Size: 3 to 5 person-years. This is research; no verified OS kernel has a maintained SMP functional-correctness proof.
