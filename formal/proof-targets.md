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

### E4. Revoke refines the specification

- Module: a new `NonosExtraction/CapCoreRevokeRefinement.lean` over
  `ModCapabilitiesCoreStep`, beside `CapCoreRefinesRefinement.lean`, whose
  `abs` it uses.
- Caller: none in the image yet. The capability core is the target object
  model (`formal/SCOREBOARD.md`); the current `sys_cap_revoke` clears a mask of
  capability bits, and its rule is proved in
  `formal/Formal/Proofs/Revoke.lean`. This refinement holds for the core
  that replaces it. Copy, Mint, Move and Delete are proved against
  `Formal.Cap.Step`; Revoke is the one operation of the core that is not.
- The proof goes in four steps, each a theorem of its own:
  1. `is_desc_spec`: `is_desc(t, fuel, x, a)` answers whether `x` reaches
     `a` within `fuel` parent links through what `get` reads.
  2. The first loop hangs every slot that reaches `a` directly off `a` and
     changes nothing else. Its `is_desc` runs on tables it has already
     changed; hanging a descendant off `a` changes the answer of no slot and only
     shortens chains, so the answers are those of the tables it began with.
  3. The second loop empties exactly the slots whose parent is `a`.
  4. `revoke_refines`, below. Under `Inv`, every chain is shorter than the
     clock (`link` makes each parent older, `born` puts every stamp below
     the clock), so fuel equal to the clock finds every descendant: the `isDesc_complete` of the spec.
- IPC state is per thread (`Formal.Cap.Ipc.space`, the table a thread acts
  on): `hrun` names a running thread acting on `c` table, as every table
  step `Acts` does.
- Move and Delete share this IPC half: `move_refines` and `delete_refines`
  (`CapCoreRefinesRefinement.lean`) conclude the step to
  `Formal.Cap.cancelled (abs …) (abs …)`, the specification post-state
  with the waiters of every emptied slot woken, and assume nothing about it.
  That the kernel `cancel_gone`, run by `life::run` after Delete, Move and
  Revoke, performs `Formal.Cap.cancelled` is the open half below. No release
  row claims E4 complete until it is proved.
- The IPC half of Revoke, waking a thread blocked through a slot it
  cleared, is kernel state outside the tables of the core. `hipc` takes it as
  given here. Its code is `cancel_gone` (`src/capabilities/core/ipc`),
  run after the revoke of the core; refining it to `Formal.Cap.cancelGone`, with
  `send`, `receive`, `reply` and `transfer` to their steps, discharges
  `hipc`.

```lean
theorem revoke_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hd : Std.U32)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (hrun : ∃ u, base.ipc.th u = .running ∧ base.ipc.space u = c.val)
    (hinv : Formal.Cap.Inv P (abs kd base t clock))
    (hipc : Formal.Cap.cancelGone (abs kd base t' clock') base.ipc = base.ipc)
    (hstep : capabilities.core.step.step t clock c (.Revoke hd) = ok (r, t', clock')) :
    (r = .Ok () → Formal.Cap.Step P (abs kd base t clock) (abs kd base t' clock')) ∧
    (r ≠ .Ok () → t' = t ∧ clock' = clock)
```

### E5. Create refines the specification

- Module: a new `NonosExtraction/CapCoreCreateRefinement.lean` over a new
  `ModCapabilitiesCoreCreate`, the module_crate extraction of
  `src/capabilities/core/create.rs`, using `abs` from
  `CapCoreRefinesRefinement.lean`.
- Caller: `core::make`, which makes endpoints and notifications for the
  running kernel (`capabilities::held`). It picks the id from
  `core::objects`: the generation sits above the index, and an index is
  used again only with its generation advanced, so no capability anywhere
  names the id. `hfresh` states that.
- `make` refuses a process that is not running in IPC, as `Step.create`
  requires; `hrun` takes it as given here.

```lean
theorem create_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hd : Std.U32)
    (o : Std.U64) (kind cls : Std.U8) (rights : Std.U16)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (hrun : ∃ u, base.ipc.th u = .running ∧ base.ipc.space u = c.val)
    (hinv : Formal.Cap.Inv P (abs kd base t clock))
    (hfresh : (abs kd base t clock).created o.val = none)
    (hkind : kd kind ≠ .process)
    (hcls : P.classOf o.val (kd kind) = cls.val)
    (hstep : capabilities.core.create.create t clock c hd o kind cls rights = ok (r, t', clock')) :
    (r = .Ok () → Formal.Cap.Step P (abs kd base t clock) (abs kd base t' clock')) ∧
    (r ≠ .Ok () → t' = t ∧ clock' = clock)
```

### E6. Members refine threadJoin and threadLeave

- Module: a new `NonosExtraction/CapCoreMemberRefinement.lean` over a new
  `ModCapabilitiesCoreMember`, the module_crate extraction of
  `src/capabilities/core/member.rs` and `life.rs`, using `abs` from
  `CapCoreRefinesRefinement.lean`.
- Caller: thread create and thread exit, through `capabilities::held`
  (`join` and `leave`), and spawn and the last exit (`open` and `close`).
- `join` refines `Step.threadJoin` when the thread is `Fresh` and the
  process `Acts`; the kernel does not check freshness itself, so `hfresh`
  takes it as given, and that the thread id allocator gives it is a further
  target.
- `leave` of a thread that is not the last refines `Step.threadLeave`;
  of the last, `threadLeave` then `exit` (two steps). The kernel sets the
  the space of the leaver to `NO_TABLE` where `threadLeavePost` sets it to the thread
  itself: `abs` must read `NO_TABLE` as the pid of the thread, or the
  specification changes first, reviewed.
- `open` refines the spawn side of `create` for a process object, and
  `close` refines `exit` table half.

```lean
-- join: hinv, hfresh : Fresh (abs ..) tid, hacts : Acts (abs ..) group,
--   join t group key tid = ok t' → Step P (abs .. t) (abs .. t').
-- leave: hmember, hinv, leave t group key tid = ok (closed, t') →
--   (¬closed → Step P (abs .. t) (abs .. t')) ∧
--   (closed → ∃ m, Step P (abs .. t) m ∧ Step P m (abs .. t')).
```

## Spec (formal/Formal/Cap)

### F1. A received badge was minted by a holder of the unbadged capability: proved

`formal/Formal/Cap/Badge.lean`: `ipc_badge_auth`, stated as reviewed, over the
invariant `BadgeInv` (every derivation link points at a capability with the
same badge or none), preserved by every step (`badge_step`, `badge_reachable`).
Axioms: propext, Quot.sound or fewer.

### F2. M3 integrity

Restated for IPC state per thread (reviewed): `slot_integrity`,
`slot_integrity_policy`, `obj_integrity` and `maps_integrity` concluded
`∃ c, s.ipc.th c = .running ∧ Holds s c o`, the running state of `c` first
thread. With a state per thread that is false, not weaker: a sibling acts
while the first thread is blocked. They now conclude
`∃ c, Acts s c ∧ Holds s c o`: a live process holding authority over `o`, one
of whose threads runs in its table. `acts_iff_running_member` shows, in every
reachable state, that the running thread is one of `c` (`Member`).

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

### F4. The class mask of a table changes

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

## Kernel contracts without a model yet

### K1. Freeing an address space

`memory::paging::manager::cleanup_address_space_keeping` is an unsafe fn.
Its contract: no CPU runs on the tables of the space or will switch to them,
nothing reads or writes its frames from elsewhere (a foreign guest
supervisor copy), and every frame another process still maps is in `keep`,
sorted. Taking the space out of the manager stops new switches and maps; it
cannot stop a CPU already on it. Its two callers discharge it by argument
(process release after the last thread of the group is off every CPU, under
`without_peer_calls`, with `take_kept` sorted list; the relocation attack
on a space it made and never ran). A target: a model of the paging
manager table and the CPUs' current spaces in which the release order
(finalize, then release) is shown to establish the first clause.
