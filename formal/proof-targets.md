# Proof targets

Theorem statements for the extracted kernel, each marked proved or open,
with its module, its premises and the live caller that makes it matter. A
proof is accepted only when `lake build` in its project has zero errors and its
`#print axioms` shows nothing beyond `propext`, `Classical.choice` and
`Quot.sound` (formal/: `scripts/check_axioms.sh`; extraction:
`tools/ratchets/stated_axioms.py`). A statement may not be weakened to make it
provable: change it here first, with the reason, and have it reviewed again.

## Extraction (verification/extraction/lean)

### E1. The ACPI owner gate: proved

`NonosExtraction/AcpiOwnerOnlyRefinement.lean`, `owner_only_is_membership`,
over the module_crate extraction of `owner_gate.rs`, whose `Iter::any` is the
shared definition. Axioms: propext, Classical.choice, Quot.sound.

### E2. Surface slices cover the range exactly: proved

`NonosExtraction/SurfaceCapSlicesRefinement.lean`, over
`ModSyscallDispatchRouterSurfaceHandlersCap`. `cap::slices` maps a closure
over `0..div_ceil(len, max)`; the surface handlers validate a surface one
usercopy range at a time through it. `slice_spec`: on the extracted closure,
for `i * max < len` and `base + len < 2^64`, the call never fails and returns
`(base + i * max, min(len - i * max, max))`. `count_spec`: the extracted
`div_ceil` is `⌈len / max⌉`. `slices_tile`: for `i < ⌈len / max⌉` each slice
is non-empty and at most `max` long, each ends where the next begins, the
first begins at `base`, and the lengths sum to `len`. `Range::map` is opaque
in the extraction, so that the iterator yields the values of the closure for
`0..n` in order is its documented semantics, a premise of the composition.
Axioms: propext, Classical.choice, Quot.sound.

### E3. Usable RAM runs: proved

`NonosExtraction/UsableRunsRefinement.lean`: `touches_is_overlap` and
`covers_is_containment`, for a table of at most 128 runs. Axioms: propext,
Classical.choice, Quot.sound. `add_len` and `adds_len`
(`UsableRunsAddRefinement.lean`): `add` keeps the length within 128, so every
table built by `add` from `EMPTY` meets that bound.

### E4. Revoke refines the specification: proved

- Module: `NonosExtraction/CapCoreRevokeRefinement.lean` over
  `ModCapabilitiesCoreStep`, read through the cell and index views of
  `CapCoreViewRefinement.lean`.
- Proved: `revoke_refines_all`, Revoke table step refines
  `Formal.Cap.Step.revoke` over a well-formed derivation index (`IdxOk`),
  and on every outcome, `IndexBroken` included, empties only the revoked
  the derivations of the slot (`revoke_step`, `revoke_safe`). `step_exact`
  (`CapCoreRunRefinement.lean`) gives the specification step of every call with
  its post-state named, `Formal.Cap.cancelled` for the three calls that can
  empty a slot. `cancel_gone_abs` (`CapCoreCancelAbsRefinement.lean`) proves
  that the kernel `cancel_gone`, which `life::run` runs after Delete, Move
  and Revoke, performs `Formal.Cap.cancelled`, for an IPC state whose
  blocked threads act on a table index.
- `run_refines` (`CapCoreLifeRunRefinement.lean`) composes the two through
  `life::run`: from a `Good` state, under the IPC premises of
  `cancel_gone_abs` over the state before the call, a call that returns `Ok`
  is one `Formal.Cap.Step` of `absI`, the IPC state included, and a refused
  call leaves `Held` as it was. Axioms: propext, Classical.choice and
  Quot.sound; `Held` holds no opaque library type.
- Caller: none in the image. The capability core is the target object
  model; the running `sys_cap_revoke` clears a mask of capability bits, and
  its rule is proved in `formal/Formal/Proofs/Revoke.lean`.
- IPC state is per thread (`Formal.Cap.Ipc.space`, the table a thread acts
  on): `hrun` names a running thread acting on `c` table, as every table
  step `Acts` does.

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
Classical.choice, Quot.sound. The target statement:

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

### E6. Members refine threadJoin and threadLeave: proved

- Module: `NonosExtraction/CapCoreMemberRefinement.lean`, over the core step
  module, which extracts `member::join` with `Held` (modules.json `with`).
  `join_refines` is proved there: a join that returns either leaves `Held`
  as it was or moves `absI` by `threadJoin` (ghost base `joinBase`), the
  label named (`StepAs`); so does `leave_refines` (`CapCoreLeaveRefinement.lean`), for a member
  that is not the last and not the leader, under the named premise
  `ReplyPair`, which is two halves of `Formal.Cap.IpcInv`, kept by every
  step (`CapCoreLeaveInvRefinement.lean`: the `_inv` forms take the
  invariant in its place).
  The leader leaving while threads remain refines the separate step
  `Step.threadLeaveLeader` (`leave_leader_refines`), which keeps the table
  live for them. `close` refines `exit` (`CapCoreCloseExitRefinement.lean`,
  `close_refines`): its Delete loop is a chain of `.delete p` steps
  (`DelChain`, `close_loop_spec`), then one `.exit p` step to `exitPost`
  of the state reached, read with `closeBase`, under `IpcInv` of the start and
  the named shape premises. `delete_succeeds` makes `close` spent-clock
  fallback (reparent and clear by hand) unreachable while
  clock + slots ≤ u64::MAX, so it is dead code in every state the theorem
  covers. The whole `leave` of the last member is `leave_last_refines`
  (`CapCoreLeaveLastRefinement.lean`): the step `.threadLeave t`, then
  the `close` chain of `.delete g` and `.exit g`, with the kernel
  premises of the state `close` starts from carried there by
  `abandon_shape`, `reset_shape` and `space_set_shape`. E6 is proved for
  every leave, under the named premises of each theorem.
- Caller: thread create and thread exit, through `capabilities::held`
  (`join` and `leave`), and spawn and the last exit (`open` and `close`).
- `join` refines `Step.threadJoin` when the thread is `Fresh` and the
  process `Acts`; the kernel does not check freshness itself, so `hfresh`
  takes it as given. `choose_pid_spec` (`PidChooseRefinement.lean`, over
  `src/process/core/table/pid_alloc.rs`) proves that the allocator returns
  only a nonzero id its predicate called free; `allocate_tid` passes
  `pid_taken`, true when `held::holds` finds a live table at the id, so
  that id has `maskOf t = none` in `absI` (`choose_pid_fresh`).
  `fresh_absI` (`JoinFreshRefinement.lean`) derives `Fresh` from the
  kernel state: no live table at the id and a space slot that is
  `NO_TABLE` or the id; `join_refines_held` is `join_refines` with
  `hfresh` replaced by those two facts. `SpaceListed`
  (`SpaceMemberRefinement.lean`): every space slot other than `NO_TABLE`
  names a group whose member list holds the thread, so a thread in no
  member list has an idle slot (`spaceIdle_of_member`); `join_member`
  (`SpaceJoinRefinement.lean`) and `leave_member`
  (`SpaceLeaveRefinement.lean`, through `close_member` for the last
  leave) prove that `member::join` and `member::leave` keep it. `open_member` (`SpaceOpenRefinement.lean`, over
  `life::open`, extracted into the core step module) proves that an open
  keeps it when no other thread is listed in the group of the pid and
  the member and table vectors have one length; run and `set_mask` keep
  it too (`SpaceRunRefinement.lean`). Every writer of `Held`, `make`
  included, keeps that premise and one owner per table, `SameLen`, under
  the premises of its refinement (`LenRunRefinement.lean`, `LenCloseRefinement.lean`,
  `LenMaskRefinement.lean`, `LenLeaveRefinement.lean`, `LenMakeRefinement.lean`);
  under it `Held::owned` returns (`owned_ok`). Thread create:
  `chosen_join_refines` (`ThreadJoinRefinement.lean`) refines the join of
  a pid `choose_pid` returned, under the named premises that `pid_taken`
  is true on a live table and on a listed thread. Open: those two as
  facts of the process table.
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

### E7. Integrity and confinement of `life::run`: proved

`NonosExtraction/CapCoreLifeIntegrityRefinement.lean`. Through
`run_refines`, the specification `slot_integrity` and
`authority_confinement` hold of the extracted `life::run`: a successful call
that changes a capability slot of an existing object was made possible by
an acting process holding a capability to it (`run_slot_integrity`, under
`Formal.Cap.Inv` of the state before), and a call keeps every holding inside
a transfer-closed policy that covered the holdings before it
(`run_confined`, under `IpcInv`). `CapCoreLifeBadgeRefinement.lean` adds
`run_badge` (a call keeps `BadgeInv`: a badged capability traces back to a
mint from an unbadged one), `run_label_confined` (holdings stay within a
labelled policy, new objects labelled by their one holder) and
`run_obj_integrity` (notification words, thread levels and memory objects
change only on authority over them). `runs_reachable`
(`CapCoreLifeRunsRefinement.lean`): runs of every entry but create, the last leave included, from a `Ready` state
with a reachable abstraction stay so. Axioms as for `run_refines`.

### E8. The class mask change refines `maskSet`: proved

`NonosExtraction/CapCoreMaskRefinement.lean`, over the extracted
`core::mask::narrow` that `held::set_class_mask` reaches. `narrow_spec`:
from `Good` tables in which a running thread acts on the table, `narrow`
writes the new mask, deletes through `step` every capability it shuts out,
and the result is a chain of `Step.delete`s of that process, each labelled
(`DelChain`), then `Step.maskSet` labelled, leaving that step post state. The kernel writes the
mask before the Deletes and the specification after them; the two orders
agree because a Delete reads no mask (`deletePost_maskSetPost`). Named
premises: the mask stays within the ceiling, and the clock has room for one
tick per slot. `set_mask_refines` (`CapCoreSetMaskRefinement.lean`) carries
it to the whole extracted `set_mask`: not owned, nothing changes; owned, the
chain and `maskSet` end in `absI` of the state after, the one `cancel_gone`
waking the waiters the spec Deletes wake (`cancel_gone_abs`).

## Spec (formal/Formal/Cap)

The specification targets, F1 to F6, are on [their own page](proof-targets-spec.md).

## Kernel contracts without a model

### K1. Freeing an address space

`memory::paging::manager::cleanup_address_space_keeping` is an unsafe fn.
Its contract: no CPU runs on the tables of the space or will switch to them,
nothing reads or writes its frames from elsewhere (a foreign guest
supervisor copy), and every frame another process still maps is in `keep`,
sorted. Taking the space out of the manager stops new switches and maps; it
cannot stop a CPU already on it. Its two callers discharge it by argument
(process release after the last thread of the group is off every CPU, under
`without_peer_calls`, with `take_kept` sorted list; the relocation attack
on a space it made and never ran). Open: a model of the paging
manager table and the CPUs' current spaces in which the release order
(finalize, then release) is shown to establish the first clause.
