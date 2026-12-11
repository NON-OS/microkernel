/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The extracted IPC state of `src/capabilities/core/ipc` as the specification
(`ipcAbs`): the state of each thread, the table it acts on, its last delivery and
the reply right it holds, read from the extracted vectors; a thread past
their end keeps what `base` gives it, and a `NO_TABLE` entry with no table
at that index reads as the pid of the thread (`spaceAbs`). `absI` is the whole core, tables, IPC
and clock, as one `Formal.Cap.St`. Under `IpcShape`, the per-thread vectors
of one length and every queue head, tail and link and owed reply naming a thread, the
the threads of the specification are the extracted ones (`ipcRel_abs`), so the
transfer refinement `IpcRel` premise is discharged (`transfer_refines_abs`).
-/

import NonosExtraction.CapCoreTransferRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

abbrev Msg := capabilities.core.ipc.types.Msg

/-- The payload of a message: its first `len` words. -/
def msgAbs (m : Msg) : List Nat := (m.words.val.take m.len.val).map (·.val)

def tAbs : TSt → Formal.Cap.TState
  | .Running => .running
  | .SendBlocked ep h b m call => .sendBlocked ep.val h.val b.val (msgAbs m) call
  | .RecvBlocked ep h _ => .recvBlocked ep.val h.val
  | .ReplyWait s => .replyWait s.val

def dAbs (d : capabilities.core.ipc.types.Delivered) : Formal.Cap.Pid × Formal.Cap.Badge × List Nat :=
  (d.«from».val, d.badge.val, msgAbs d.msg)

/-- The table thread `p` acts on, read from its kernel entry `x` with `n`
    tables. `NO_TABLE` (`u32::MAX`, `ipc/types.rs:41`) marks a thread that
    has not started or has ended: `Ipc::reach` fills new entries with it
    (`ipc/types.rs:117`), `space_of` answers it past the vector
    (`ipc/types.rs:139`), and `leave` and `close` write it
    (`member.rs:56`, `life.rs:153`). With no table at that index
    (`n ≤ NO_TABLE`), every lookup through it finds nothing: `live` and
    `get` answer false and `None` for an index past the tables
    (`slot.rs:33`, `slot.rs:43`), as a lookup through the pid of the thread
    finds nothing while no process lives there (`Formal.Cap.Fresh`). It is
    read as `p`, the value of the specification for such a thread
    (`threadLeavePost`, `Ipc.empty`). -/
def spaceAbs (n p : Nat) (x : Std.U32) : Nat :=
  if n ≤ x.val ∧ x = capabilities.core.ipc.types.NO_TABLE then p else x.val

theorem spaceAbs_of_lt {n p : Nat} {x : Std.U32} (h : x.val < n) : spaceAbs n p x = x.val := by
  unfold spaceAbs; rw [if_neg (by omega)]

/-- **The extracted IPC state as the specification**, with `n` tables. -/
def ipcAbs (b : Formal.Cap.Ipc) (ipc : Ipc) (n : Nat) : Formal.Cap.Ipc :=
  { b with
    th := fun p => match ipc.th.val[p]? with | some x => tAbs x | none => b.th p
    space := fun p => match ipc.space.val[p]? with | some x => spaceAbs n p x | none => b.space p
    inbox := fun p => match ipc.inbox.val[p]? with | some x => x.map dAbs | none => b.inbox p
    replyTo := fun p => match ipc.reply_to.val[p]? with
      | some x => x.map (·.val) | none => b.replyTo p }

/-- Tables, IPC state and clock as one specification state. -/
def absI (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables) (ipc : Ipc)
    (clock : Std.U64) : Formal.Cap.St :=
  abs kd { base with ipc := ipcAbs base.ipc ipc t.length } t clock

theorem absI_ipc (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables) (ipc : Ipc)
    (clock : Std.U64) : (absI kd base t ipc clock).ipc = ipcAbs base.ipc ipc t.length := rfl

/-- The per-thread vectors have one length, and every queue head, tail and
    link and every owed reply names a thread. `Ipc::new` and `Ipc::reach` keep them so. -/
structure IpcShape (ipc : Ipc) : Prop where
  space : ipc.th.length = ipc.space.length
  inbox : ipc.th.length = ipc.inbox.length
  reply : ipc.th.length = ipc.reply_to.length
  qheads : ∀ (i : Nat) (q : capabilities.core.ipc.types.Queue), ipc.queues.val[i]? = some q →
    ∀ x, q.head = some x → x.val < ipc.th.length
  owed : ∀ (p : Nat) (q : Std.U32), ipc.reply_to.val[p]? = some (some q) → q.val < ipc.th.length
  next : ipc.th.length = ipc.next.length
  qtails : ∀ (i : Nat) (q : capabilities.core.ipc.types.Queue), ipc.queues.val[i]? = some q →
    ∀ x, q.tail = some x → x.val < ipc.th.length
  links : ∀ (p : Nat) (x : Std.U32), ipc.next.val[p]? = some (some x) → x.val < ipc.th.length

theorem IpcShape.heads {ipc : Ipc} (S : IpcShape ipc) (o : Std.U64) (x : Std.U32)
    (h : headV ipc o = some x) : x.val < ipc.th.length := by
  unfold headV at h
  cases e : ipc.queues.val[(ixV o).val]? with
  | none => rw [e] at h; cases h
  | some q => rw [e] at h; exact S.qheads _ q e x h

theorem IpcShape.tails {ipc : Ipc} (S : IpcShape ipc) (o : Std.U64) (x : Std.U32)
    (h : (ipc.queues.val[(ixV o).val]?).bind (·.tail) = some x) : x.val < ipc.th.length := by
  cases e : ipc.queues.val[(ixV o).val]? with
  | none => rw [e] at h; cases h
  | some q => rw [e] at h; exact S.qtails _ q e x h

/-- **Under `IpcShape` the threads of the specification are the extracted ones.** -/
theorem ipcRel_abs (b : Formal.Cap.Ipc) (n : Nat) {ipc : Ipc} (S : IpcShape ipc) :
    IpcRel ipc n (ipcAbs b ipc n) where
  len := by rw [S.space]
  run := fun p h => by
    unfold runB at h
    show (match ipc.th.val[p.val]? with | some x => tAbs x | none => b.th p.val) = _
    split at h
    · rename_i e; rw [e]; rfl
    · cases h
  space := fun p hp hn => by
    show (match ipc.space.val[p.val]? with | some x => spaceAbs n p.val x | none => b.space p.val) = _
    unfold spaceV at hn ⊢; rw [List.getElem?_eq_getElem hp] at hn ⊢
    exact spaceAbs_of_lt hn
  recv := fun p e h l hth => by
    show (match ipc.th.val[p.val]? with | some x => tAbs x | none => b.th p.val) = _
    rw [hth]; rfl
  heads := S.heads

/-- A transfer keeps the number of tables, so `absI` reads `NO_TABLE` alike
    before and after it. -/
theorem transfer_len (t : Tables) (ipc : Ipc) (clock : Std.U64) (c ep src : Std.U32)
    (S : IpcShape ipc) :
    capabilities.core.ipc.transfer.transfer t ipc clock c ep src ⦃ r => r.2.1.length = t.length ⦄ := by
  have base : t.length = t.length := rfl
  unfold capabilities.core.ipc.transfer.transfer
  simp only [right_send, right_grant, bind_tc_ok]
  step with endpoint_spec t ipc c ep 1#u16
  rcases r with ke | er
  swap
  · simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  obtain ⟨_, _, _, _, hq, _⟩ := r_post ke rfl
  simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok, lift, space_of_spec,
    handle_ok_spec, get_spec]
  split
  · simp
  split
  swap
  · simp
  split
  · simp
  step with peek_spec ipc ke.object hq (fun x hx => S.heads _ x hx)
  rcases o1 with _ | ⟨r2, land⟩
  · simp [core.option.Option.ok_or,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  simp only [core.option.Option.ok_or, bind_tc_ok]
  show WP.spec (if land = 0#u32 then _ else _) _
  split
  · simp
  split
  swap
  · simp
  split
  · simp
  step with admits_has t (spaceV ipc r2) _
  split
  swap
  · simp
  unfold capabilities.core.ipc.rule.tick
  simp only [lift, bind_tc_ok]
  rcases hn : U64.checked_add clock 1#u64 with _ | n
  · simp [core.option.Option.ok_or,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  simp only [core.option.Option.ok_or, bind_tc_ok, put_spec, WP.spec_ok]
  exact (shape_putV _ _ _).1

/-- **IPC transfer refines `Step.transfer` over the whole abstract state**,
    with `IpcShape` in place of `IpcRel`. -/
theorem transfer_refines_abs (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (ipc : Ipc) (clock : Std.U64) (c ep src : Std.U32)
    (hslots : P.slots = 4096) (hsend : P.sendRight = 0) (hgrant : P.grantRight = 2)
    (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096) (hcls : ClassesNamed P kd t)
    (hkd : KindsNamed kd) (S : IpcShape ipc) (Q : QueuesNamed t ipc) :
    capabilities.core.ipc.transfer.transfer t ipc clock c ep src ⦃ r =>
      (∀ x, r.1 = .Ok x → Formal.Cap.Step P (absI kd base t ipc clock) (absI kd base r.2.1 ipc r.2.2)) ∧
      (∀ e, r.1 = .Err e → r.2 = (t, clock)) ⦄ := by
  have h := spec_and (transfer_refines P kd { base with ipc := ipcAbs base.ipc ipc t.length } t ipc
    clock c ep src hslots hsend hgrant hrow hcls hkd (ipcRel_abs base.ipc t.length S) Q)
    (transfer_len t ipc clock c ep src S)
  apply WP.spec_mono h
  rintro r ⟨⟨h1, h2⟩, hl⟩
  refine ⟨fun x hx => ?_, h2⟩
  unfold absI; rw [hl]; exact h1 x hx

#print axioms transfer_refines_abs

end NonosExtraction.CapCoreView
