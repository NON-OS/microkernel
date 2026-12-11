# Proof targets

Theorem statements written and reviewed but not yet proved. A proof is
accepted only when `lake build` in its project has zero errors and its
`#print axioms` shows nothing beyond `propext`, `Classical.choice` and
`Quot.sound` (formal/: `scripts/check_axioms.sh`; extraction:
`tools/ratchets/stated_axioms.py`). A statement may not be weakened to make it
provable: change it here first, with the reason, and have it reviewed again.

Each entry names the project, the module the theorem goes in, what it imports,
and the live caller that makes it matter.

## Extraction (verification/extraction/lean)

### E1. The ACPI owner gate: proved

`NonosExtraction/AcpiOwnerOnlyRefinement.lean`, `owner_only_is_membership`,
over the module_crate extraction of `owner_gate.rs`, whose `Iter::any` is the
shared definition. Axioms: propext, Classical.choice, Quot.sound.

### E2. Surface slices cover the range exactly

- Module: a new `NonosExtraction/SurfaceCapSlicesRefinement.lean` over
  `ModSyscallDispatchRouterSurfaceHandlersCap`.
- Caller: the surface handlers validate a surface one usercopy range at a time.
- Needs a real definition of `Range::map` and its iteration first (an opaque
  today).

```lean
-- For max ≠ 0 and base + len < 2^64: the slices, in order, are
-- (base + i * max, min max (len - i * max)) for i < ⌈len / max⌉; consecutive
-- slices abut, none is empty, none exceeds max, and their lengths sum to len.
```

### E3. Usable RAM runs: proved

`NonosExtraction/UsableRunsRefinement.lean`: `touches_is_overlap` and
`covers_is_containment`, for a table of at most 128 runs. Axioms: propext,
Classical.choice, Quot.sound. That `add` keeps the length within 128 is still
to be proved of `add`.

## Spec (formal/Formal/Cap)

### F1. A received badge was minted by a holder of the unbadged capability: proved

`formal/Formal/Cap/Badge.lean`: `ipc_badge_auth`, stated as reviewed, over the
invariant `BadgeInv` (every derivation link points at a capability with the
same badge or none), preserved by every step (`badge_step`, `badge_reachable`).
Axioms: propext, Quot.sound or fewer.

### F2. M3 integrity

Proved for capability slots, notification words, thread levels, memory
objects and mappings: `formal/Formal/Cap/Integrity.lean`, `slot_integrity`,
`slot_integrity_policy`, `obj_integrity` and `maps_integrity` (axioms propext,
Classical.choice, Quot.sound or fewer). `mem_seal` may remove a writable
mapping of the sealed object from any address space; `maps_integrity` states
that exception. Open: the statement below, with the acting process named per
call (`StepBy`) rather than shown to exist.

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
