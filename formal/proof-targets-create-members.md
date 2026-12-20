# Proof targets: extraction E5 and E6

The refinement proofs for create and for thread join and leave.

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
