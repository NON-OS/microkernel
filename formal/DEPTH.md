# NØNOS and seL4: where the proofs stand, and the road past seL4

eKisNonos, 2026-11-24. The NØNOS facts are from `551bbd34` and the
`docs/tcb-architecture-review` branch of the staging repository (`58c621c1`).
The seL4 facts are from primary sources, each cited with its date: the l4v and
seL4 git trees, docs.sel4.systems, sel4.systems, and the papers. Where a
source is stale, the newer one is used and the disagreement is noted.

## 1. Property by property

| Property | seL4 (Nov 2026) | NØNOS today |
|---|---|---|
| Functional correctness, abstract spec to C | Proved and maintained in CI on ARM, ARM_HYP, AARCH64, RISCV64 and X64. It is a forward simulation from the C, through a Haskell-derived executable spec, to the abstract spec. It also covers absence of undefined behaviour and termination of every call. The fastpath is proved on the ARM variants only (`Fastpath_C.thy` exists for ARM, ARM_HYP and AARCH64, none for RISCV64 or X64). [Klein et al. SOSP 2009; TOCS 32(1) 2014; l4v master 1eb6773, 2026-11-24; verified-configurations.md, 2026-10-24] | **None.** There is no whole-kernel specification and no refinement. `formal/` is a state-machine model of the security core with five invariants, and its tables are generated from the Rust; it is not related to the code by a proof. `verification/extraction` proves 1,174 extracted entry points (391 crates, 2,920 theorems) one function at a time; each is a pure decision function with no locks or state. `verification/lean` has 201 modules and 1,618 theorems. The capability "model" is a bit test on a 44-bit word. |
| Binary translation validation | ARM only: Sewell, Myreen and Klein, PLDI 2013, gcc 4.5.1. At -O2 the check succeeded for 214 of 266 function pairs; the rest, including the fastpath, were assumed. A RISC-V claim dates from 2021. The `AsmRefine` proof session is excluded on RISCV64, AARCH64 and X64, and graph-refine has had no code change since 2021, so this is not demonstrably maintained. [PLDI 2013; TOCS 2014 §4.7; l4v run_tests; graph-refine] | **None.** `verification/ASSUMPTIONS.md:85` registers `tool:rustc-nightly-2026-01-16`: "The compiler, a nightly, generates what the source says." That one row is the whole binary-level story. Separately, the extraction corpus rests on the opaque `core.sync.atomic.compiler_fence` of Aeneas, which is a Lean axiom outside the standard three (`ASSUMPTIONS.md:156`; it reaches ConstantTimeAes, Ct and EdField). |
| Integrity and authority confinement | Proved on the abstract spec and carried to C by refinement on ARM, RISCV64 (2021) and AARCH64 (Apr 2025, including hyp and FPU). Not on ARM_HYP or X64. It assumes DMA is off and the system matches a well-formed policy. It cost 7.4 person-months. [Sewell et al. ITP 2011; TOCS 2014 Thms 6–7] | **On a model only.** `formal/` proves capability monotonicity, the syscall gate, W^X and isolation over its own `Step`, which is unrelated to the code. The Kani harnesses and per-function refinements cover pieces of the gate. No integrity theorem is about the running kernel. |
| Confidentiality and noninterference | Intransitive noninterference ("nonleakage", TOCS 2014 Thm 8) on ARM, RISCV64 and AARCH64 (Aug 2026). It holds between scheduling domains, not arbitrary threads, under a static partition schedule with non-timer interrupts off and DMA off. Timing channels are excluded. It cost 40.7 person-months. [Murray et al. S&P 2013; sel4 news 2026-08-24] | **None.** |
| capDL system initialisation | ARM only, and for a design model of the initialiser, not its C code (Thms 9–10). [Boyton et al. ICFEM 2013; TOCS 2014] | **None.** The boot-time spawn plan and the attestation path have tests and per-function proofs (`boot_proofs`, 13 tests; `stark_proofs`, 12 tests), not a theorem about the initial state. |
| WCET | A static, sound analysis (Chronos and ILP) on the ARM1136 i.MX31 with L2 off. The bound was 436 µs per syscall against 81 µs observed. It is not an Isabelle theorem and is not maintained; re-establishing it for 64-bit MCS on RISC-V is listed as ongoing work. [TOCS 2014 Table II; Sewell et al. RTAS 2016; seL4 Summit 2026 abstract] | **None.** |
| Multicore | **Not verified.** Every verified configuration pins `KernelMaxNumNodes 1`. A static multikernel proof is scheduled for Q3 2028 (Proofcraft). The 2012 clustered-multikernel work was a one-off and is not maintained. [verified configs; sel4.systems/roadmap 2026-11-06; von Tessin SFMA 2012] | NØNOS runs SMP (`src/smp`). No proof addresses concurrency; `formal/` interleaves atomic steps. The capability path relies on one lock (`process/caps` `MUTATE`) and on SeqCst ordering that no model checks. |
| Time protection | Not verified for seL4 at C level on any architecture. Proofs exist over generic models (Sison et al. FM 2023; Buckley et al. 2023), and the l4v branches are experimental (last commit 2026-05-22). [trustworthy.systems/projects/timeprotection; Sison 2026] | **None.** `extraction/ct` proves two constant-time comparison functions functionally correct, and proves an old pair disagreed. Constant-time behaviour itself is not proved. |
| MCS scheduler | C proof done on RISC-V (rt branch, no `sorry` in AInvs, Refine or CRefine). AArch64 is due Q3 2027. There are no security proofs on MCS. [roadmap 2026-11-06; news 2026-06-29] | Not applicable; no scheduler proof. |
| What is assumed | About 340 lines of assembly, about 1,200 lines of boot code, cache/TLB/machine interface as axioms, hardware, and the compiler except where binary validation applies. **No DMA:** "none of our verified configurations take into account … System MMU or IOMMU … or the kernel startup at boot". [assumptions.html 2026-08-28; verified-configurations.md] | Everything outside `formal/` parameters. `formal/` takes signature verification, revocation, structural manifest checks and the attestation gate as opaque inputs. |
| Size | 8,700 lines of C at the original proof. Today about 10,000 SLOC on RISC-V and 12,600 on AArch64. About 1.1 M lines of proof. The original effort was about 20 person-years, estimated at about 6 to redo for a new kernel. [SOSP 2009; fact sheet 2026-11-23; FAQ Apr 2025] | Ring 0 is 186,747 code lines (x86_64). The phase-5 budget is about 67,000, and the capability/IPC/memory-object core is about 10,000 phys lines. [13-migration-plan.md] |

**Plainly: on every row NØNOS is behind seL4.** It has a capable proof toolchain (Lean, Aeneas, Kani, Verus) and a large per-function corpus. It has no refinement of any whole subsystem, and the trusted core that a refinement would target does not exist yet in Rust (phase 3 of the migration).

Where seL4 itself stops, and so where "deeper" is open ground:

- SMP: not verified.
- DMA and the IOMMU: assumed absent.
- Boot: assumed.
- Binary validation: only on ARMv7, and not demonstrably maintained.
- WCET: an unmaintained 2011 analysis.
- Time protection: not proved.
- Nothing above the kernel: not the loader, nor the cryptography on the trust path, nor admission.

## 2. Roadmap

### Acceptance criteria for every milestone

- Zero `sorry`.
- Axiom closure within `propext`, `Classical.choice` and `Quot.sound`, printed per headline theorem.
- Checked in CI, with no `continue-on-error`.
- Bound to code that runs. The refinement table row of each theorem names the live caller that makes it matter, and a binding into code the compiler can delete fails CI.
- Every platform fact it rests on is a named hypothesis in the theorem statement, never an axiom.

Sizes are in expert person-years and assume one to three proof engineers who know Lean and Aeneas. The sizes are calibrated against the published figures of seL4, scaled to a 10,000-line core in a memory-safe source language.

The program is about 25 to 40 person-years. Calendar time is five to eight years with a team of four or five. The milestones that pass seL4 (M5 to M9) are research, and they could slip.

### M1. Abstract spec of the trusted core

The abstract spec covers capabilities, IPC, memory objects and scheduling, together with its security invariants.

**M1a: capabilities. Done in this session.** See §3.

M1b to M1d extend `Formal/Cap` to:

- endpoints, send/receive/call/reply with badges;
- notifications;
- MemoryObject, AddressSpace and `as_map`;
- threads and band scheduling.

Theorems:

- `Inv P s` is preserved by every `Step`.
- `as_isolation`: a user frame is mapped into an address space only through a MemoryObject capability whose holder could map it.
- `ipc_badge_auth`: a received badge was minted by the holder of the unbadged parent.
- `sched_priority_bound`: the band of a thread never exceeds the maximum of its setter.

Size: 1 to 1.5 person-years.

### M2. Whole-core refinement, Rust to spec

**Prerequisite.** The phase-3 core is written as one pure module, `step(&mut CapState, Call) -> Result`, with no lock, atomic or allocation inside, loop-explicit and closure-free. Aeneas then extracts the whole core, not a sample of functions.

Theorems:

- `core_refines`: for every reachable extracted state `c`, every call, and `R c a`, `extracted.step c call = ok c'` implies `∃ a', Step P a a' ∧ R c' a'`. An error result implies that `a` is unchanged and that the precondition of the spec fails.
- `core_total`: `extracted.step` never returns `fail` or `div`. This rules out panics, overflows and nontermination, because Aeneas makes those explicit.
- The shell: the lock around `step` is the only writer of `CapState`. This is a Kani/syntactic check plus a linearizability lemma under the single lock.

Size: 3 to 5 person-years. the two refinement layers of seL4 took about 11 person-years for the ownership of C. Rust removes the heap-typing half of that, and Aeneas removes the C semantics.

Honest limit: this proves the core, not the kernel. The kernel around it (APIC, IOMMU drivers, SMP bring-up, ACPI) stays trusted behind named interface hypotheses, as `13-migration-plan.md` already says.

### M3. Integrity, authority confinement and noninterference across capsules

Integrity and authority confinement:

- `integrity`: every step by subject `p` changes only objects that `pas p` permits.
- `authority_confinement`: the authority graph stays within the policy closure.

Both are proved on `Formal.Cap.Step` and carried to Rust through M2.

Noninterference:

- `nonleakage`: for two states equivalent at domain `d`, after a step by any domain they are still equivalent at `d`. This uses unwinding over the flows of the policy.

Assumptions: a static domain schedule, as seL4 needs, plus the device interrupts and DMA conditions that M6 discharges.

Size: integrity 0.7 to 1 person-years; noninterference 3 to 4 person-years (seL4: 40.7 person-months).

### M4. SMP: past seL4

seL4 has no SMP proof (§1). The NØNOS core single-lock design makes a proof tractable.

Theorems:

1. `lock_linearizable`: under a memory model, every concurrent execution of the core is equivalent to some sequential `Step` sequence. Use RC11 or a Lean x86-TSO/ARMv8 model.
2. The lock-free read path (`authority::snapshot`, the epoch check in `resolver`) refines an atomic read: no call is decided on a token older than a completed revoke. Today this is argued in a comment in `process/caps/authority.rs`.
3. TLB shootdown: after an unmap returns, no core translates the unmapped page.

Size: 3 to 5 person-years. This is research; no verified OS kernel has a maintained SMP functional-correctness proof.

### M5. Beyond the kernel: boot chain and attestation

Theorems:

- `loader_measures`: the measurement the loader extends equals the digest of the bytes it jumps to.
- `stark_trailer_sound`: the STARK verifier accepts only if the statement of the trailer holds. This assumes FRI soundness as a named hypothesis with its error bound, not as an axiom.
- `admission_refines`: the userland verifier capsule and `process_create`/`process_start` together refine `formal/` `admission`, now with the verdict object.

Size: 2 to 3 person-years. seL4 assumes boot entirely.

### M6. Devices, DMA and user memory

The statements below were agreed with the drivers-and-userland session. They are stated against the broker of the today (`src/hardware/broker`), because that is what runs: claims are `(device, pid, epoch)` records, and drivers hold capability bits. The standard image carries 37 DMA-capable drivers, all CPL 3 capsules. No ring-0 code programs DMA except through the broker.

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

This fails today: the shared-group posture is in no signed field (ledger H-03). It needs a code change before it can be proved.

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
- the MSI window `0xFEE00000–0xFEF00000`;
- the TPM window `0xFED40000–0xFED45000`;
- every IOAPIC page;
- the HPET page;
- the LAPIC page;
- every MCFG ECAM span.

The last five were the H-01 hole; the fix of the drivers session for it is uncommitted. Without this theorem, a driver can remap other devices' BARs through ECAM and break P1 from the side.

**P2, user memory in system calls.**

- **(a) One way in.** Every ring-0 access to a user address goes through `usercopy`. This is checked syntactically over the sources of the image, with a named allowlist for the foreign peer writes (`process/foreign/peer_chunk.rs`, `peer_fill.rs`, `guest_name.rs`). Those write guest frames after `translate_in_asid`, by design.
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

It covers MMIO, PIO, IRQ and DMA grants. PIO grants exclude `0xCF8–0xCFF`. Configuration writes are limited to the claimed function command bits and the listed quirk bits (`command_rule.rs:51-63`).

**P4, availability (new).**

```
no_unprivileged_oom : a capsule with only CoreExec, IPC and Memory cannot exhaust the kernel heap
```

This is suspected false today (ledger H-06): `MkCapsuleLoad` holds five 16 MiB copies at once, and the IPC payload allocation cannot fail. The target quota-charged kernel objects make it provable.

**Basis.**

- The extracted VT-d table encodings (`extraction/iommu`).
- The broker claim and grant code, extracted once it is written in the loop-explicit style.
- A hardware contract as named hypotheses: the IOMMU walks exactly the table, and invalidation completes before the call returns.

**Size:** 3 to 4 person-years. seL4 has no proof here; its proofs assume DMA is off.

### M7. Cryptography on the trust path

**Ed25519.** `ed25519_verify_correct`: the extracted Rust verify equals RFC 8032 verify over the field and group defined in Lean. `verification/lean` has the field (`ed_field`), not the curve law.

**ML-DSA-65 (FIPS 204).** Today it is C (pqclean, about 2,500 lines plus 1,094 lines of FIPS 202), so it is unextractable. Two options:

- Port it to Rust and extract it.
- Leave ring 0 in phase 4 as the plan says, and prove the userland verifier instead.

**Constant time.** `ct_verify`: the extracted functions' control flow and memory addresses do not depend on secret inputs. This is a Lean information-flow type over the Aeneas output. Verification of a public signature has few secrets; the obligation applies to the signing and key handling that stay in the TCB.

Size: 3 to 5 person-years. Comparable work exists (HACL*, libcrux), but none is in Lean on this code.

### M8. Binary-level assurance

Option A: translation validation of rustc/LLVM output for the object code of the core against the Aeneas-extracted semantics. This needs a Lean x86-64 (and AArch64) ISA model and a per-function symbolic equivalence. It is about 3 to 5 person-years and the riskiest milestone.

Option B, which is honest and cheap: state the assumption precisely in `ASSUMPTIONS.md` and pin the toolchain hash in the corpus root:

- Aeneas/Charon MIR semantics match those of rustc.
- rustc and LLVM preserve the MIR semantics for this target and these flags.
- Inline assembly (entry, context switch, about 600 lines across arches) is correct.

Recommendation: do Option B now and Option A after M2. seL4 binary validation covers ARMv7 only and is not demonstrably maintained.

### M9. Timing channels and WCET

WCET:

- A loop-bound theorem for every core call: `step_bounded`, each call executes at most N extracted Lean steps. This is a bound on the program, not on time.
- A hardware timing bound needs a timing model the vendors don't publish. State it as such.

Time protection (cache colouring, flush-on-domain-switch) is research. seL4 has not proved it either. Target the Sison et al. hardware–software contract approach.

Size: 2 to 4 person-years. Status should be published as "not proved" until it is.

### Order

```
M1a ─► M1b–d ─► M2 ─► M3
              │       └─► M4 (needs M2 single-lock shell)
              ├─► M5 ─► M7
              └─► M6
M8B now; M8A after M2; M9 after M2
```

M1 is spec-first, as the Haskell prototype of seL4 was. The phase-3 Rust is written against `Formal.Cap.Step`, so the refinement is designed in, not retrofitted.

## 3. Milestone 1a: delivered

`formal/Formal/Cap/` holds 6 files, 1,462 lines and 80 theorems. It builds with Lean 4.15.0 and core only; there is no mathlib.

Commands run, all clean:

```
lake build                            Build completed successfully
scripts/check_axioms.sh               check_axioms: ok   (39 headline lines, was 24)
python3 -I scripts/gen_tables.py --check   exit 0
```

Every new headline theorem rests on `[propext, Quot.sound]` or fewer; `revocation_complete` rests on no axiom.

| Theorem | Statement |
|---|---|
| `inv_reachable` | The invariant holds in every reachable state. It covers: masks within the ceiling; held classes in the mask; every capability traces to a created object; derivation links are live, same-object, rights-shrinking and older; handles are valid; process names are live. |
| `capability_integrity` | Every capability is to a kernel-created object with no extra right, and its parent slot holds the same object with at least its rights. |
| `derived_within_ancestor`, `derivation_acyclic` | Rights shrink along every derivation chain, and the derivation relation is a forest. |
| `ceiling_respected` | `class_mask ⊆ CEILING`, and the class of no held capability is outside the mask or the ceiling. |
| `class_mask_fixed`, `new_mask_bounded` | Masks never grow, and the mask of a child is within its creator mask and the ceiling. |
| `revocation_complete`, `revoke_keeps_source` | After `cap_revoke(a)`, nothing is derived from `a`, and `a` itself remains. |
| `delete_keeps_derivation` | Deleting an intermediate slot hides no descendant from the revoke of an ancestor. |
| `authority_from_authority` | No step creates authority to an existing object. |
| `fresh_process_named_once`, `exit_unnames` | There is no pid-reuse authority. |
| `revokeExec_spec`, `revoke_enabled` | A computable revoke meets the relational spec, and the bound on its walk (the clock) is its termination proof. |

What it is not: it is not bound to code. The object-capability table does not exist in Rust until phase 3. It is the specification that the refinement targets of M2.

Design decisions the spec forced, carried into phases 07 and 08:

- **G1.** `cap_delete` re-links the children of the deleted slot to its parent.
- **G2.** `cap_move` re-points the children of the moved slot.
- **G3.** `cap_copy` into another process needs a Grant right that the Process kind lacks of 07. The design drops cross-process `cap_copy`, so capabilities cross only by IPC transfer over an endpoint with Grant, as in seL4. Dropping it makes `MayWrite` the table of the caller and shrinks the spec.
- **G4.** Process exit requires an empty table.

G1, G2 and G4 hold, with one addition: teardown is preemptible between slots. Phase 3 is designed around one pure `step(&mut CapState, Call)` module over fixed arrays, with no lock, atomic, allocation or closure inside.

### Findings about the code of the today (for the interim, until phase 5)

- `MkCapGrant` and `MkCapRevoke` are live. They are in the registry (`abi/registry/mk2.rs:29`) and are routed through `microkernel_ops/ops2.rs:33` to `sys_cap_grant` and `sys_cap_revoke`.
- The handler calls `grant_rule::grant_decision`. `extraction/sweep/capability_grant_rule` does not export it; it exports only the four helpers. So the decision that actually runs on the grant path has no extracted proof. Fix: one entry in the sweep crate plus a refinement lemma, as a separate commit.
- `process::caps::reissue` on `Change::Grant` publishes to group members one by one. If minting fails partway, some threads hold the grant and others do not. Minting is deterministic in practice (the key is present or absent for the whole loop), so this is not a hazard today. It is an unstated assumption, and it belongs in `ASSUMPTIONS.md` or in a pre-check before the loop.

## 4. The scoreboard

`formal/scripts/scoreboard.py` generates `formal/SCOREBOARD.md` and `formal/scoreboard.json` from the built image. Nothing in them is written by hand.

The run below is x86_64, the default `microkernel-core` feature set, and the release profile (`opt-level 3`, fat LTO), built with the verification stack merged on top. The merges of Main since the last run deleted loader code and added spawn, TPM and NUMA calls, so the denominator moved: 7,726 functions before, 7,858 now.

| Measure | Value |
|---|---:|
| Function symbols in the ELF | 2,119 |
| NØNOS functions with code in the image, inlined included | 7,858 |
| Refined to a whole-kernel spec | 0 |
| Extracted, tied by a theorem to the formal/ model | 6 (0.1%) |
| Extracted with a property theorem | 410 (5.2%) |
| Extracted, no property theorem yet | 521 (6.6%) |
| Not extracted; file included by a test or Kani crate | 1,315 (16.7%) |
| No evidence | 5,606 (71.3%) |
| Extracted functions in compiled files | 2,581 |
| … of which have any code in the image | 937 |
| `unsafe` blocks / `unsafe fn` / `unsafe impl` | 1,087 / 324 / 17 |
| `asm!` / `global_asm!` / `naked_asm!`, plus `.S` files | 245 / 2 / 16, plus 12 |
| unsafe and asm sites marked proved or modelled | 0 of 1,691 |
| Registered assumptions | 154 |
| … of which Lean axioms outside the standard three | 74 |
| the seven open assumptions of seL4 closed by NØNOS | 0 |

How each measure is taken:

- **Inlined functions.** These are counted from the DWARF of the post-LTO object of the rustc. A function counts only if it is inlined into a function whose symbol survives the link. `linker.ld` discards `.debug*`, so the linked image has no DWARF. The debug build `.text`, `.rodata` and `.data` are the same size as those of the release image.
- **The "tested" tier is file-level.** It means the file of the function is `#[path]`-included by a `*_proofs` crate, not that a test exercises that function.
- **Extracted functions with no code in the image.** The largest single fact here: 1,644 of the 2,581 extracted functions in compiled files have no instruction DWARF can attribute to them in this image. Either nothing reachable in this feature set calls them, or every call was folded into a constant. The other profiles need the same run before any of these is called dead.

Reproduce:

```sh
NONOS_SIGNING_KEY=<any 32-byte seed> cargo build --release --target x86_64-nonos.json \
  -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem
CARGO_TARGET_DIR=<dir> CARGO_PROFILE_RELEASE_DEBUG=1 CARGO_PROFILE_RELEASE_STRIP=none \
  NONOS_SIGNING_KEY=<seed> cargo rustc --release --bin nonos-kernel --target x86_64-nonos.json \
  -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem -- -C save-temps
python3 -I formal/scripts/scoreboard.py --elf target/x86_64-nonos/release/nonos-kernel \
  --deps target/x86_64-nonos/release/nonos-kernel.d \
  --dwarf-obj <dir>/x86_64-nonos/release/deps/nonos_kernel-*-cgu.0.rcgu.o \
  --dwarf-image <dir>/x86_64-nonos/release/deps/nonos_kernel-<hash> --commit <sha>
```

## 5. Progress since the first report

### Specification

`formal/Formal/Cap` now covers M1a, M1b and M1c: 128 theorems in 2,860 lines. The full `formal/` build and the axiom gate pass (51 lines), and the only axioms are `propext` and `Quot.sound`. The axiom gate is `check_axioms.sh`.

- **Capabilities.** Cross-process `cap_copy` is dropped; capabilities move between processes only by IPC transfer over an endpoint with Grant. `cap_move` is confined to the table of the caller.
- **IPC.**
  - `delivery_authorized`: every message is the reply to the call of the receiver, or carries the badge of a Send capability its sender held, to an endpoint the receiver held with Receive.
  - `badge_origin`: badges appear only by minting.
  - `reply_only_to_caller` and `reply_once`: reply rights are one-shot.
  - `notification_authorized`: only Signal holders set notification bits.
  - Blocked threads hold the capability they blocked through, and revoke cancels them.
- **Memory.**
  - `map_authorized`: a page is mapped only by a holder of Map on both the address space and the memory object, and of MapWrite for a writable mapping.
  - `no_frame_aliasing`: two mappings of one frame are mappings of one object.
  - `sealed_not_writable`, `sealed_stays`: sealing is effective and permanent.

### Proofs bound to running code

The two tools are:

- `tools/extraction/module_crate.py` extracts every function of a kernel file, whatever its signature.
- `tools/extraction/never_fails.py` proves, function by function, that the extracted code returns normally on every input: no overflow, out-of-bounds index, division by zero or panic, any of which halts this kernel.

Each theorem is checked by Lean. A proof that rests on `sorry`, or on any axiom beyond the standard three, is dropped rather than counted. Of these proofs, 462 modules are listed in `verification/extraction/modules.json`, and CI rebuilds each one and fails on drift. The result at the tip of this branch, measured on the shipped x86_64 image built from it. Counting rules:

- A function counts as proved only when a theorem *statement* names it, directly, through an `open … renaming` alias, or through a crate-root wrapper whose whole body calls it.
- An earlier rule matched names anywhere in a proof file, including tactic text and doc comments, and over-counted. The 311 reported before that rule was tightened is superseded by these figures. The "start of work" column was measured under the old rule, so it overstates where we began.
- A function whose translated body is `sorry` is not counted as extracted.
- Private functions count. Aeneas documents a private function on one line, `Source: … -/`, with no `Visibility:` line, and an earlier pattern skipped every such function, both in the prover and in the scoreboard.
- Proofs of code with no instructions in the shipped image are listed, not counted: 863 functions (`proved_not_in_image` in `scoreboard.json`).
  - 302 are derived methods or closures (`clone`, `eq` and the like) the compiler erases.
  - 56 are in aarch64 or riscv64 files.
  - 505 are ordinary functions nothing in this image calls.
    - 87 have no caller anywhere in the kernel `src/`, in any build: their name appears only where it is defined. These are dead code, to be removed together with their proofs. The scoreboard flags them as `no_caller_in_src`.
    - The others are named somewhere else in `src/`. Each may be called in another build, or may share its name with a different function; deciding which needs a check by type, not by text.

| | Start of work | Now |
|---|---:|---:|
| Running kernel functions with a property theorem | 132 | 410 |
| Extracted kernel functions with code in the image | 253 | 937 |
| Distinct running kernel functions proved never to fail |, | 339 |

The last row counts the property-tier functions of the image that a `_never_fails` the statement names of theorem. Counted the same way, the previous image had 336; its reported 337 came from an earlier count.

### W^X: what the model covers and what it does not

`formal/Formal/Proofs/WX.lean` proves that no reachable state maps a page writable and executable. It does so by taking `perm.wx = false` as a premise of each mapping step (`mmap`, `load`, `protect`). The premise is the claim that every path writing a user leaf refuses W+X. The model has no step for one process mapping into the address space of another, so `MkPeerMap`, `MkPeerProtect` and the lazy fill of the span of a guest were covered only through the mapper they call, not by a step of their own.

On a later change those paths did refuse at the mapper:

- `MkPeerMap`, eager and lazy, and `MkPeerProtect` all install through `map_page_in_asid`, whose `is_wx_violation` check refuses W+X.
- The ELF loader `plan::build` calls `validate::input_fields`, which refuses a W+X segment before any page is mapped.

So no W+X user page was reachable there. But the peer syscalls refused late. A lazy span recorded the protection and a surface was unpinned before the mapper refused. `fix/mmap-wx` moves the refusal to the top of both syscalls, as `peer_prot::wx_refused`, before anything changes. `extraction/peer-prot` proves that rule on the extracted code: `wx_refused_iff`, true exactly when bits 0 and 1 are both set.

The gap on the code side is closed by source pins on `kernel-wx-install-pins` (`kernel_proofs/src/wx_install_pins.rs`):

- `install_mapping` and `install_mapping_in_asid` each have exactly one caller, `map.rs` and `map_in_asid.rs`, found by walking `src/`, so a new caller fails the pin.
- Each of those callers checks `is_wx_violation` before its one install.
- The two direct entry writers outside the manager, `MMU::map_single_page` and `AddressSpace::map_page`, check the same before they write.

`PolicyRefinement.is_wx_violation_iff` proves that check on the extracted code. With the pins landed, W^X for the user half of the running kernel is that theorem plus the pins, not the premise of the model alone. The bootloader identity map of low memory is W+X and kernel-only until `clear_low_half`: a stated exception.

### What blocks the rest

- **Loops.** A loop whose state is one unsigned counter is proved when the counter, the room left below its width, or the room left in a slice it walks decreases at every step (`loop.spec_decr_nat`). Loops over a range, whose safety depends on the range their caller passes, still need a bound invariant written by hand.
- **Formatting impls.** `Formatter` is an axiom in the library of Aeneas, which holds back 86 formatting impls. They are not counted: admitting that axiom would break the standard-axioms rule.
- **Atomics.** Atomic operations are modelled by when they panic (a load on Release or AcqRel, a store on Acquire or AcqRel, a fence on Relaxed), not by the value an update leaves: Aeneas passes an atomic by shared reference, so a write is not visible to its caller in this model.
- **Library calls.** `Std/External.lean` gives real definitions, with specifications, to the core functions kernel code calls and Aeneas leaves as axioms: option and boolean combinators, tuple and slice equality, slice-iterator folds, and integer conversions. The specification of a combinator asks that its closure never fail, and the prover discharges that by unfolding the closure in place.
- **Slice indexing.** Many slice-indexing functions can genuinely panic on short input. Their "may fail" result is correct, and each is listed in the run reports.
- **Large closures.** About 900 kernel files have module closures too large for a per-file crate. A sample of 40 reaches past 3,000 files, which is the whole kernel again. Reaching them needs extraction sliced by item, not by file.
- **Partial translations.** Where Aeneas skips declarations it cannot translate, the rest of its output is now kept. That brought in 124 more modules. The 56 whose partial output does not compile are dropped.

### Tried and set aside: Aeneas over the whole kernel crate

Charon reads the whole kernel crate for `x86_64-nonos` in under four minutes. Aeneas then aborts on many items in it:

- iterators over references, from both `core` and the kernel;
- trait-declaration signatures;
- some type declarations.

Three workarounds were tried. All failed:

- **Excluding modules and re-running Charon.** This costs a full build per exclusion: 48 rounds in two hours, with no batch translated.
- **Pruning failing declarations from Charon JSON output.** This converges in 28 rounds, but the dependency cascade leaves 291 of about 37,800 function declarations, and the generated `TypesExternal.lean` does not compile.
- **Batched starts with bisection.** This is bound by the same build cost.

This route needs Aeneas to handle those constructs upstream. Until then, per-file crates are the working path.
