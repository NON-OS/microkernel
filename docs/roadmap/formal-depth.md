# Formal verification: the road past seL4

The milestones past seL4, with their acceptance criteria and sizes. Where the
proofs stand is [formal/DEPTH.md](../../formal/DEPTH.md); the extracted
targets are [formal/proof-targets.md](../../formal/proof-targets.md).

### Acceptance criteria for every milestone

- Zero `sorry`.
- Axiom closure within `propext`, `Classical.choice` and `Quot.sound`, printed per headline theorem.
- Checked in CI, with no `continue-on-error`.
- Bound to code that runs. The refinement table row of each theorem names the live caller that makes it matter, and a binding into code the compiler can delete fails CI.
- Every platform fact it rests on is a named hypothesis in the theorem statement, never an axiom.

Sizes are in expert person-years and assume one to three proof engineers who know Lean and Aeneas. The sizes are calibrated against the published seL4 figures, scaled to a 10,000-line core in a memory-safe source language.

The program is about 25 to 40 person-years. Calendar time is five to eight years with a team of four or five. The milestones that pass seL4 (M5 to M9) are research, and they could slip.

### M1. Abstract spec of the trusted core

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
- `ipc_badge_auth`: a received badge was minted by the holder of the unbadged parent. Proved in `Formal/Cap/Badge.lean` for every reachable state: the derivation links of a badged capability reach, through capabilities to the same object with the same badge, one whose parent is unbadged or absent.
- `sched_priority_bound`: the band of a thread never exceeds the maximum of its setter.

Size: 1 to 1.5 person-years.

### M2. Whole-core refinement, Rust to spec

**Prerequisite.** The phase-3 core is written as one pure module, `step(&mut CapState, Call) -> Result`, with no lock, atomic or allocation inside, loop-explicit and closure-free. Aeneas then extracts the whole core, not a sample of functions.

Theorems:

- `core_refines`: for every reachable extracted state `c`, every call, and `R c a`, `extracted.step c call = ok c'` implies `∃ a', Step P a a' ∧ R c' a'`. An error result implies that `a` is unchanged and that the precondition of the spec fails.
- `core_total`: `extracted.step` never returns `fail` or `div`. This rules out panics, overflows and nontermination, because Aeneas makes those explicit.
- The shell: the lock around `step` is the only writer of `CapState`. This is a Kani/syntactic check plus a linearizability lemma under the single lock.

Size: 3 to 5 person-years. The two seL4 refinement layers took about 11 person-years for C. Ownership in Rust removes the heap-typing half of that, and Aeneas removes the C semantics.

Honest limit: this proves the core, not the kernel. The kernel around it (APIC, IOMMU drivers, SMP bring-up, ACPI) stays trusted behind named interface hypotheses, as `13-migration-plan.md` already says.

### M3. Integrity, authority confinement and noninterference across capsules

Integrity and authority confinement:

- `integrity`: every step by subject `p` changes only objects that `pas p` permits. Proved in `Formal/Cap/Integrity.lean` for capability slots, notification words, thread levels, memory objects and mappings (`slot_integrity`, `obj_integrity`, `maps_integrity`): a step that changes one of them at an existing object was made possible by a running process holding a capability to it; `mem_seal` may also remove a writable mapping of the sealed object from any address space. Open: the acting process named per call.
- `authority_confinement`: the authority graph stays within the policy closure. Proved in `Formal/Cap/Confine.lean` for existing objects and in `Formal/Cap/Label.lean` (`label_confinement`) for new ones too, under a policy over labels with each new object labelled by its one holder (`fresh_unique`).

Both are proved on `Formal.Cap.Step` and carried to Rust through M2.

Noninterference:

- `nonleakage`: for two states equivalent at domain `d`, after a step by any domain they are still equivalent at `d`. This uses unwinding over the flows of the policy.

Assumptions: a static domain schedule, as seL4 needs, plus the device interrupts and DMA conditions that M6 discharges.

Size: integrity 0.7 to 1 person-years; noninterference 3 to 4 person-years (seL4: 40.7 person-months).

### M4. SMP: past seL4

seL4 has no SMP proof. The NØNOS core single-lock design makes a proof tractable.

Theorems:

1. `lock_linearizable`: under a memory model, every concurrent execution of the core is equivalent to some sequential `Step` sequence. Use RC11 or a Lean x86-TSO/ARMv8 model.
2. The lock-free read path (`authority::snapshot`, the epoch check in `resolver`) refines an atomic read: no call is decided on a token older than a completed revoke. This is argued in a comment in `process/caps/authority.rs`.
3. TLB shootdown: after an unmap returns, no core translates the unmapped page.

Size: 3 to 5 person-years. This is research; no verified OS kernel has a maintained SMP functional-correctness proof.

### M5. Beyond the kernel: boot chain and attestation

Theorems:

- `loader_measures`: the measurement the loader extends equals the digest of the bytes it jumps to.
- `stark_trailer_sound`: the STARK verifier accepts only if the statement of the trailer holds. This assumes FRI soundness as a named hypothesis with its error bound, not as an axiom.
- `admission_refines`: the userland verifier capsule and `process_create`/`process_start` together refine `formal/` `admission`, now with the verdict object.

Size: 2 to 3 person-years. seL4 assumes boot entirely.

### M6. Devices, DMA and user memory

The statements below are stated against the broker (`src/hardware/broker`), because that is what runs: claims are `(device, pid, epoch)` records, and drivers hold capability bits. The standard image carries 37 DMA-capable drivers, all CPL 3 capsules. No ring-0 code programs DMA except through the broker.

**P1, DMA confinement.**

```
dma_confined : Reachable s → enforcing s → acsIsolated s f →
  dmaReach s f ⊆ ⋃ { frames g | g ∈ dmaGrants s (domainOf s f) }
```

- It quantifies over every PCI function with Bus Master set, not only claimed ones. Boot leaves Bus Master on for display functions (`bus/pci/assign/boot_command.rs`).
- `enforcing s` (an IOMMU unit is translating) is a hypothesis. The standard image builds `nonos-dma-unconfined-posture`, and under it `MkDmaMap` returns host-physical addresses, so the theorem is false there by design.
- `acsIsolated` covers peer-to-peer reach behind a port without ACS (`nonos-shared-group-posture`). The alternative is to put peer BARs into `dmaReach`.

**P1b, the posture is attested.**

```
unconfined_is_attested : ¬ enforcing s ∨ sharedGroup s → signedPosture s ≠ confined
```

This does not hold: the shared-group posture is in no signed field (ledger H-03). It needs a code change before it can be proved.

**P1c, device revoke.**

```
device_revoke_complete : Step s (exit p) s' → claimedBy s f p → enforcing s →
  dmaReach s' f = ∅ ∧ irqTargets s' f = ∅
```

The order exists in code. `process/exit/devices.rs:43-48` turns Bus Master off, then drains grants, then detaches. An unmap clears the IOMMU entry and invalidates the IOTLB before the frame is scrubbed and freed. A failed unmap quarantines the frame.

**P1d, MMIO grants.**

```
mmio_grant_confined : Reachable s → g ∈ mmioGrants s →
  ∃ f bar, liveClaim s g.owner f ∧ pages g ⊆ bar f bar ∧ Disjoint (pages g) forbidden
```

`forbidden` is:

- RAM;
- the kernel image;
- every IOMMU register window;
- the MSI window `0xFEE00000-0xFEF00000`;
- the TPM window `0xFED40000-0xFED45000`;
- every IOAPIC page;
- the HPET page;
- the LAPIC page;
- every MCFG ECAM span.

The last five are ledger H-01. Without this theorem, a driver can remap other devices' BARs through ECAM and break P1 from the side.

**P2, user memory in system calls.**

- **(a) One way in.** Every ring-0 access to a user address goes through `usercopy`. This is checked syntactically over the image sources, with a named allowlist for the foreign peer writes (`process/foreign/peer_chunk.rs`, `peer_fill.rs`, `guest_name.rs`). Those write guest frames after `translate_in_asid`, by design.
- **(b) Single fetch.** Each user struct is read once (`read_user_value`). The re-walk in `surface_registry/pin/register_check.rs` is modelled as a check, not as a second read.
- **(c) Frames.**

  ```
  copy_never_after_free : a copy reads or writes no frame after that frame free begins
  ```

  The argument is ordering, across `copy.rs` (interrupts masked), `direct.rs` (a per-piece re-walk), and `unmap_page.rs` (every CPU acknowledges the shootdown before the free). This is an SMP property and shares the memory model of M4.

**P3, the driver grant bound.**

```
driver_grant_bound : Reachable s → g ∈ grants s →
  liveClaim s g.owner (dev g) (epoch s) ∧ pciId (dev g) ∈ manifest g.owner
```

It covers MMIO, PIO, IRQ and DMA grants. PIO grants exclude `0xCF8-0xCFF`. Configuration writes are limited to the command bits of the claimed function and the listed quirk bits (`command_rule.rs:51-63`).

**P4, availability (new).**

```
no_unprivileged_oom : a capsule with only CoreExec, IPC and Memory cannot exhaust the kernel heap
```

This is suspected false (ledger H-06): `MkCapsuleLoad` holds five 16 MiB copies at once, and the IPC payload allocation cannot fail. The quota-charged kernel objects of the target make it provable.

**Basis.**

- The extracted VT-d table encodings (`extraction/iommu`).
- The broker claim and grant code, extracted once it is written in the loop-explicit style.
- A hardware contract as named hypotheses: the IOMMU walks exactly the table, and invalidation completes before the call returns.

**Size:** 3 to 4 person-years. seL4 has no proof here; its proofs assume DMA is off.

### M7. Cryptography on the trust path

**Ed25519.** `ed25519_verify_correct`: the extracted Rust verify equals RFC 8032 verify over the field and group defined in Lean. `verification/lean` has the field (`ed_field`), not the curve law.

**ML-DSA-65 (FIPS 204).** It is C (pqclean, about 2,500 lines plus 1,094 lines of FIPS 202), so it is unextractable. Two options:

- Port it to Rust and extract it.
- Leave ring 0 in phase 4 as the plan says, and prove the userland verifier instead.

**Constant time.** `ct_verify`: the extracted functions' control flow and memory addresses do not depend on secret inputs. This is a Lean information-flow type over the Aeneas output. Verification of a public signature has few secrets; the obligation applies to the signing and key handling that stay in the TCB.

Size: 3 to 5 person-years. Comparable work exists (HACL*, libcrux), but none is in Lean on this code.

### M8. Binary-level assurance

Option A: translation validation of rustc/LLVM output for the core object code against the Aeneas-extracted semantics. This needs a Lean x86-64 (and AArch64) ISA model and a per-function symbolic equivalence. It is about 3 to 5 person-years and the riskiest milestone.

Option B, which is honest and cheap: state the assumption precisely in `ASSUMPTIONS.md` and pin the toolchain hash in the corpus root:

- The MIR semantics of Aeneas/Charon match those of rustc.
- rustc and LLVM preserve the MIR semantics for this target and these flags.
- Inline assembly (entry, context switch, about 600 lines across arches) is correct.

Recommendation: do Option B now and Option A after M2. The binary validation of seL4 itself covers ARMv7 only and is not demonstrably maintained.

### M9. Timing channels and WCET

WCET:

- A loop-bound theorem for every core call: `step_bounded`, each call executes at most N extracted Lean steps. This is a bound on the program, not on time.
- A hardware timing bound needs a timing model the vendors don't publish. State it as such.

Time protection (cache colouring, flush-on-domain-switch) is research. seL4 has not proved it either. Target the Sison et al. hardware-software contract approach.

Size: 2 to 4 person-years. Status should be published as "not proved" until it is.

### Order

```
M1a ─► M1b-d ─► M2 ─► M3
              │       └─► M4 (needs M2 single-lock shell)
              ├─► M5 ─► M7
              └─► M6
M8B now; M8A after M2; M9 after M2
```

M1 is spec-first, as the Haskell prototype of seL4 was. The phase-3 Rust is written against `Formal.Cap.Step`, so the refinement is designed in, not retrofitted.
