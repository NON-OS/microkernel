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
  `ModCapabilitiesCoreStep`, over the cell and index views of
  `CapCoreViewRefinement.lean`. The fixed-array core `abs`
  (`CapCoreRefinesRefinement.lean`) was removed with that core and is
  rebuilt on the views in M2.
- Caller: none in the image yet. The capability core is the target object
  model (`formal/SCOREBOARD.md`); the current `sys_cap_revoke` clears a mask of
  capability bits, and its rule is proved in
  `formal/Formal/Proofs/Revoke.lean`. This refinement holds for the core
  that replaces it. Copy, Mint, Move and Delete were proved against
  `Formal.Cap.Step` on the fixed-array core and are open again on the Vec
  core (M2); Revoke was never proved.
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
  (fixed-array core, to be re-proved in M2) concluded the step to
  `Formal.Cap.cancelled (abs …) (abs …)`, the specification post-state
  with the waiters of every emptied slot woken, and assume nothing about it.
  That the kernel `cancel_gone`, run by `life::run` after Delete, Move and
  Revoke, performs `Formal.Cap.cancelled` is proved in
  `CapCoreCancelAbsRefinement.lean` (`cancel_gone_abs`), for an IPC state
  whose blocked threads act on a table index. Composing it with each table
  step through `life::run` is still open; no release row claims E4 complete
  until it is.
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

### E5. Create refines the specification: proved

`NonosExtraction/CapCoreCreateRefinement.lean`, `create_refines`, over the
step module, which extracts `create.rs::create` with the core (modules.json
`with`). The post-state is read with `createBase`, the ghost `created` and
`made` the creation sets of an object; the caller acts on its table (`hacts`, as
every table step asks) in place of the `hrun` below. Axioms: propext,
Classical.choice, Quot.sound. The statement as first written follows.

- Module: `NonosExtraction/CapCoreCreateRefinement.lean`, over the
  extraction of `src/capabilities/core/create.rs`.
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
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m, (abs kd base t clock).maskOf c.val = some m →
      base.made c.val < P.limitOf m)
    (hstep : capabilities.core.create.create t clock c hd o kind cls rights = ok (r, t', clock')) :
    (r = .Ok () → Formal.Cap.Step P (abs kd base t clock) (abs kd base t' clock')) ∧
    (r ≠ .Ok () → t' = t ∧ clock' = clock)
```

### E6. Members refine threadJoin and threadLeave

- Module: `NonosExtraction/CapCoreMemberRefinement.lean`, over the core step
  module, which extracts `member::join` with `Held` (modules.json `with`).
  `join_refines` is proved there: a join that returns either leaves `Held`
  as it was or moves `absI` by `threadJoin` (ghost base `joinBase`).
  `leave_refines` (`CapCoreLeaveRefinement.lean`) is proved for a member
  that is not the last and not the leader, under the named premise
  `ReplyPair`, which is two halves of `Formal.Cap.IpcInv`, kept by every
  step (`CapCoreLeaveInvRefinement.lean`: the `_inv` forms take the
  invariant in its place).
  The leader leaving while threads remain refines the separate step
  `Step.threadLeaveLeader` (`leave_leader_refines`), which keeps the table
  live for them. `close` refines `exit` (`CapCoreCloseExitRefinement.lean`,
  `close_refines`): its Delete loop is a chain of `Step.delete`
  (`close_loop_spec`), and what it writes after is `exitPost` of the state
  the chain reached, read with `closeBase`, under `IpcInv` of the start and
  the named shape premises. `delete_succeeds` makes `close` spent-clock
  fallback (reparent and clear by hand) unreachable while
  clock + slots ≤ u64::MAX, so it is dead code in every state the theorem
  covers. The whole `leave` of the last member is `leave_last_refines`
  (`CapCoreLeaveLastRefinement.lean`): `threadLeave` or
  `threadLeaveLeader`, then `close` Deletes and `exit`, with the kernel
  premises of the state `close` starts from carried there by
  `abandon_shape`, `reset_shape` and `space_set_shape`. E6 is proved for
  every leave, under the named premises of each theorem.
- Caller: thread create and thread exit, through `capabilities::held`
  (`join` and `leave`), and spawn and the last exit (`open` and `close`).
- `join` refines `Step.threadJoin` when the thread is `Fresh` and the
  process `Acts`; the kernel does not check freshness itself, so `hfresh`
  takes it as given, and that the thread id allocator gives it is a further
  target.
- `leave` of a thread that is not the last refines `Step.threadLeave`;
  of the last, `threadLeave` then `exit` (two steps). The kernel sets the
  the space of the leaver to `NO_TABLE` where `threadLeavePost` sets it to the thread
  itself. `ipcAbs` reads `NO_TABLE` as the pid of the thread when no table
  sits at that index (`spaceAbs`, with the kernel lines cited there): a
  lookup through it then finds nothing, as one through a pid no process
  lives at does.
- Ghost state, like `created` in E5: `ipc.got` lives in the base state and
  the kernel never stores it. Its single writer is the wait refinement
  (`CapCoreNotifyRefinement`, which records the word a wait took); `join`
  base (`joinBase`) resets it for the joining thread, as `threadJoinPost`
  does, so a later reader cannot take it for kernel state.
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

The specification targets, F1 to F5, are on [their own page](proof-targets-spec.md).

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
