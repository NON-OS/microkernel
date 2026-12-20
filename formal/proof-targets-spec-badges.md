# Proof targets: F1 to F3

The badge, integrity and authority confinement targets of the specification.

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
