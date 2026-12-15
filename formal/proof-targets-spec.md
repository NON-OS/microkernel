# Proof targets: the specification

Part of [the proof targets](proof-targets.md), under the same rules: a proof
is accepted only when `lake build` has zero errors and `#print axioms` shows
nothing beyond `propext`, `Classical.choice` and `Quot.sound`.

### F1. A received badge was minted by a holder of the unbadged capability: proved

`formal/Formal/Cap/Badge.lean`: `ipc_badge_auth`, for every capability and so for
every badged endpoint or notification capability, over the
invariant `BadgeInv` (every derivation link points at a capability with the
same badge or none), preserved by every step (`badge_step`, `badge_reachable`).
Axioms: propext, Quot.sound or fewer.

### F2. M3 integrity

With IPC state per thread, `slot_integrity`, `slot_integrity_policy`,
`obj_integrity` and `maps_integrity` conclude `∃ c, Acts s c ∧ Holds s c o`
(the running state of the first thread of `c` would be false, not weaker: a
sibling acts while the first thread is blocked): a live process holding authority over `o`, one
of whose threads runs in its table. `acts_iff_running_member` shows, in every
reachable state, that the running thread is one of `c` (`Member`).

Proved for capability slots, notification words, thread levels, memory
objects and mappings: `formal/Formal/Cap/Integrity.lean`, `slot_integrity`,
`slot_integrity_policy`, `obj_integrity` and `maps_integrity` (axioms propext,
Classical.choice, Quot.sound or fewer). `mem_seal` may remove a writable
mapping of the sealed object from any address space; `maps_integrity` states
that exception. `StepBy st a` (`formal/Formal/Cap/Actor.lean`) names the
process a step is taken by, read off each constructor; a class mask change is
taken by the process whose mask changes. With it, `obj_by` and `maps_by`
(`ObjBy.lean`) are `obj_integrity` and `maps_integrity` with the actor named.
`StepOf P s s' a` (`StepOf.lean`) is a step with its actor as one proposition;
the refinement of the five table calls concludes it, so the extracted
`life::run` is a step taken by its caller (`run_by`,
`CapCoreLifeActorRefinement.lean`).
Open: capability slots with the actor named, and the statement below.

- Module: a new `formal/Formal/Cap/Integrity.lean`.
- `Pas` is the policy: which subject may change which object.

`Changed s s' o` holds when a slot holding a capability to `o`, a mapping in
address space `o` or of memory object `o`, notification word `o`, or the level
of thread `o` differs between `s` and `s'`. It is to be defined with the
theorem.

```lean
theorem integrity {P : Plat} (pas : Pid → ObjRef → Prop)
    (hpol : PolicyRespects P pas) {s s' : St} (hr : Reachable P s) (st : Step P s s')
    (subj : Pid) (hsubj : StepBy st subj) (o : ObjRef) (hc : Changed s s' o) : pas subj o
```

`PolicyRespects` and `StepBy` are to be defined with it: `StepBy` reads the
acting process off each constructor, and `PolicyRespects` says `pas` contains
every authority the capabilities of `s` confer.

### F3. M3 authority confinement: proved

`formal/Formal/Cap/Confine.lean`: `authority_confinement` and
`authority_confinement_reachable`, for objects that existed before the step.
`formal/Formal/Cap/Label.lean`: `label_confinement` and
`label_confinement_reachable`, for new objects too. The policy is over labels,
closed under transfer over a shared endpoint and reflexive, and each new object
takes the label of its holder; `fresh_unique` shows a new object has exactly one
holding slot, so that label is well defined.

### F4. The class mask of a table changes: specified and refined

`Step.maskSet` and `maskSetPost` are in `formal/Formal/Cap/Spec.lean`; the
premises are a live process, a mask within the ceiling, and a mask that admits
every capability the table holds. `inv_maskSet` shows `Inv` kept, and every
invariant and confinement theorem proved by induction over `Step` (`IpcInv`,
`MemInv`, `SpaceInv`, `BadgeInv`, `SchedInv`, integrity,
`authority_confinement`, `label_confinement`) covers the new step: it changes
no capability, so `Holds` is unchanged. `class_mask_fixed` states that a mask
changes only by this step and only within the ceiling. The refinement of
`core/mask.rs` below is proved: `narrow_spec`
(`verification/extraction/lean/NonosExtraction/CapCoreMaskRefinement.lean`)
and `set_mask_refines` (`CapCoreSetMaskRefinement.lean`), E8 of
`formal/proof-targets.md`.


The specification keeps the mask of a table fixed from the step that makes it.
The kernel changes it whenever the capability word of a process changes
(`core::mask::set_mask`, from `caps::apply` and `install_spawn`):
narrowing deletes every capability of a class the new mask leaves out, each
as `Step.delete` does, then sets the mask; widening only sets it.

- Module: `formal/Formal/Cap/Spec.lean` gains `Step.maskSet`, with
  `maskSetPost s p m` after the deletes; `Inv`, `IpcInv`, `MemInv` and
  `label_confinement` are to be shown preserved.
- Refinement: an extraction entry over `core/mask.rs` showing `set_mask` is
  a sequence of `delete` steps then `maskSet` (or, on a clock that runs out,
  the reparent and removal it falls back to, also as deletes).

```lean
-- | maskSet (s : St) (p : Pid) (m : Mask) :
--     s.maskOf p ≠ none →
--     (∀ h k, s.lookup ⟨p, h⟩ = some k → P.allows m k) →
--     Step P s (maskSetPost s p m)
theorem maskSet_inv {P : Plat} {s : St} {p : Pid} {m : Mask} (I : Inv P s)
    (hp : s.maskOf p ≠ none) (hk : ∀ h k, s.lookup ⟨p, h⟩ = some k → P.allows m k) :
    Inv P (maskSetPost s p m)
```

`Mask`, `P.allows` and `maskSetPost` are to be defined with it, `allows`
reading a capability class off `P.classOf` as `create` does.

### F5. Each process holds a bounded number of the objects it made

`core::quota` (on main with core::make) refuses a make by a process that
already holds its limit of live objects it made, after a sweep: 1024 for a
process whose class mask holds RegisterService, 64 for any other, the mask
being the capability word its signed manifest grants. An object counts
against its maker until it is freed, whoever holds its capabilities.

- Module: `formal/Formal/Cap/Spec.lean` gains `St.made : Pid → Nat` (live
  objects made, by maker) and `limitOf : Mask → Nat`; `Step.create` gains
  the premise `s.made c < limitOf (s.maskOf c)` and adds one to `made c`;
  freeing an object (sweep) takes one off the count of its maker.
- Statement: the bound is an invariant of every reachable state, so no
  process holds more than its limit, and the pool always has room for any
  process below its own limit while the pool is not full.

```lean
-- theorem made_bounded {P} {s} (hr : Reachable P s) (p : Pid) (m : Mask)
--     (hm : s.maskOf p = some m) : s.made p ≤ limitOf m
```

On the extracted code (`verification/extraction/lean/NonosExtraction/CapCoreQuotaRefinement.lean`,
over `core/quota.rs`): `limit_for` returns 1024 or 64; `charge`, `release`
and `forget` are proved as updates of the count and maker tables; `Acc`,
the count of each pid equal to the number of live objects naming it as maker, is
kept by a charge on a free index, a release and a forget; and `make_bounded`
shows a charge that `room` admits leaves its maker at most its limit.

In the model (`formal/Formal/Cap/Quota.lean`): `St.made` and `P.limitOf`;
`create` of an endpoint or notification (`Quota`) needs the creator below the
limit of its mask and adds one; `spawn` and `exit` reset the count of a pid.
`made_bounded` proves no process exceeds the largest limit. The statement
above, bounded by the limit of the *current* mask, does not hold: a mask
change can remove RegisterService from a process holding 1,024 objects.
The kernel checks the limit at each make only, which is `create` premise.

### F6. Noninterference between capsules: proved over the specification

The policy (`formal/Formal/Cap/Domain.lean`): process `a` may interfere with
a set of processes `D` when it is a member, holds a capability to an object a
member also holds, or has a reply owed between one of its threads and a
thread of a member. `Apart s D a` says none holds. `Kept D s s'` says
everything of `D` in `s` is the same in `s'`: every slot of every member; the
class mask, scheduling maximum and object count of a live member; what a
thread of a live member is doing, its inbox, reply right, wait bits and table;
the notification word, thread level, frames and seal of an object only
members hold; the mappings of an address space only members hold that maps
only such memory objects. The ghost clock and derivation times are global
and are no part of it.

```lean
theorem local_respect {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s) (K : SpaceInv s)
    {st : Step P s s'} {a : Pid} (hb : StepBy st a) {D : Pid → Prop} (A : Apart s D a) :
    Kept D s s'
theorem sep_step {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s) (st : Step P s s')
    {D : Pid → Prop} (S : Sep s D) : Sep s' D
theorem outside_run_kept {P : Plat} {D : Pid → Prop} {s s' : St} (hr : Reachable P s)
    (S : Sep s D) (r : OutRun P D s s') : Kept D s s' ∧ Sep s' D
```

Proved: `local_respect` (`LocalRespect.lean`), the first unwinding condition,
from the locality theorems with the actor named: `table_by`, `thread_by`,
`rest_by`, `proc_by`, `obj_by`, `maps_by`. `Sep s D` (`Sep.lean`): no outsider
may interfere with `D`; `sep_step` (`SepStep.lean`): every step, by a member
or an outsider, keeps it. `outside_run_kept` (`OutRun.lean`): from a reachable
state where `D` is separated, any run of steps each taken by a process outside
`D` keeps everything of `D`. Axioms: propext, Classical.choice, Quot.sound.

Over the code, `run_local_respect` and `run_outside_kept`
(`CapCoreLifeActorRefinement.lean`) are `local_respect` over a successful
`life::run`, whose refinement names the caller as the actor (`run_by`); the
other entries of the core are refined with no actor named.

`View D s t` (`View.lean`) is the relation the second half is stated in: `s`
and `t` are the same to `D`, slots compared up to the ghost `born`.
`view_out` (`ViewOut.lean`): a step outside a separated `D` that takes no free
pid of `D` keeps it, under `Owned` (every pid of `D` acts on the table of a
member) and `MapSep` (an address space a member holds maps only memory objects
no outsider holds). On `life::run`: `run_view_out`.

```lean
theorem step_consistent {P : Plat} {D : Pid → Prop} {s t s' t' : St} (B : Both P D s t)
    {st1 : Step P s s'} {st2 : Step P t t'} {l : Act} (d1 : Does st1 l) (d2 : Does st2 l)
    (hD : D (l.actor s)) : View D s' t'
theorem noninterference {P : Plat} {D : Pid → Prop} {s t s' t' : St} (hs : Reachable P s)
    (ht : Reachable P t) (Ss : Sep s D) (Ts : Sep t D) (Ms : MapSep s D) (Mt : MapSep t D)
    (Os : Owned s D) (Ot : Owned t D) (V : View D s t) (r : Paired P D s t s' t') :
    View D s' t'
```

Proved: `step_consistent` (`StepCons.lean`), the second unwinding condition.
`Act` (`Act.lean`) labels a call with what the caller passes and what the
kernel chooses for it; `Both` (`Seen.lean`) is `View` with the invariants and
`Sep` of both states. `noninterference` (`Noninterference.lean`): in `Paired`
runs outsiders take any steps that take no free pid of `D`, and members make
the same calls in the same order. Axioms: propext, Classical.choice,
Quot.sound.

Open: the allocation channel. Which fresh object, pid, slot and frame a call
is given is global; the theorem takes each member call as taken in both runs
and says nothing of a call that succeeds in one and fails in the other. Over
the code `run_refines` names the label of the five table calls of `life::run`
(`run_paired_both`); the other entries of the core are not labelled.
Outside the model: timing and scheduling channels, DMA (release row F-10) and
multicore (F-8).
