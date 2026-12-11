/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A thread leaving refines `Formal.Cap.Step.threadLeave`**, on the extracted
code of `src/capabilities/core/member.rs` (`leave`, with `abandon` from
`outcome.rs` and `Waits::unlist`). A leave that the opener of the table asks for,
of a member that is not the last, either leaves `Held` as it was (not the
opener, or not a member) or moves the abstract state to `threadLeavePost`:
the thread acts on no table (`NO_TABLE`, read as its own pid), runs, holds no
delivery or owed reply, the caller it owed a reply runs, and the server it
waited on owes it nothing. The leave of the last member closes the table and is
the `exit` row.

Premises, each named:
- `ReplyPair`: a thread waits on the reply of the leaver exactly when the leaver
  owes it, and a server that owes the leaver a reply is the one the leaver
  waits on. The kernel releases one caller and clears one server slot
  (`outcome.rs` `abandon`); the specification releases every such thread.
  It is the `replyPair` and `replyBack` halves of `Formal.Cap.IpcInv`, which
  every step keeps; `CapCoreLeaveInvRefinement.lean` states both theorems
  with the invariant in its place.
- `hsp` (`leave_refines`): the leaver is not the leader of the process. The
  leader leaving while other threads remain is `leave_leader_refines`,
  against `Step.threadLeaveLeader`, which keeps the table live for them.
- `ht`, `hn`, `hpast`: the leaver is inside the per-thread vectors, no table
  sits at `NO_TABLE`, and the base reads past the vectors as running with no
  owed reply.

`Waits::unlist` reaches `BTreeMap::remove`, the blanket `Borrow::borrow` and
`Vec::is_empty`, all opaque and registered (verification/extraction/
assumptions/library-calls.md); the statement is about a `leave` that
returns, and no premise or conclusion reads what they return.
-/

import NonosExtraction.CapCoreAbandonRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false
set_option linter.unusedSimpArgs false
namespace NonosExtraction.CapCoreView

theorem imu_ok_inv {α : Type} {v : alloc.vec.Vec α} {i : Std.Usize} {x : α}
    {f : α → alloc.vec.Vec α} (h : v.index_mut_usize i = ok (x, f)) :
    i.val < v.val.length ∧ f = v.set i := by
  unfold alloc.vec.Vec.index_mut_usize at h
  cases e : alloc.vec.Vec.index_usize v i with
  | ok y =>
    rw [e] at h; simp only [bind_tc_ok] at h
    injection h with h; injection h with _ h
    refine ⟨?_, h.symm⟩
    unfold alloc.vec.Vec.index_usize at e
    split at e
    · cases e
    · rename_i hx; exact (List.getElem?_eq_some_iff.mp hx).1
  | fail _ => rw [e] at h; cases h
  | div => rw [e] at h; cases h

/-- `h1` with the waits and the IPC state `leave` leaves. -/
def lvHeld (h1 : Held) (w : capabilities.core.waits.Waits) (i2 : Ipc) (sp : alloc.vec.Vec Std.U32) : Held :=
  { h1 with waits := w, ipc := { i2 with space := sp } }

/-- The base after thread `t` leaves: the ghost bits its last wait took are cleared,
    as `threadLeavePost` does. -/
def leaveBase (base : Formal.Cap.St) (t : Nat) : Formal.Cap.St :=
  { base with ipc := { base.ipc with got := Formal.Cap.setF base.ipc.got t none } }

/-- **ReplyPair** for thread `t`: a thread waits on `t` reply exactly when
    `t` owes it that reply, and a server that owes `t` a reply is the one
    `t` waits on. The kernel keeps one reply slot per server (`receive`
    refuses `OwesReply`). It is two halves of `Formal.Cap.IpcInv`, which every
    step keeps (`CapCoreLeaveInvRefinement.lean`). -/
def ReplyPair (s : Formal.Cap.St) (t : Nat) : Prop :=
  (∀ q, s.ipc.th q = .replyWait t ↔ s.ipc.replyTo t = some q) ∧
  (∀ q, s.ipc.replyTo q = some t → s.ipc.th t = .replyWait q)

def memHeld (h : Held) (m : alloc.vec.Vec (alloc.vec.Vec Std.U32)) : Held := { h with members := m }

theorem reset_ok2 (ipc : Ipc) (p : Std.U32) (r : Ipc) (hp : p.val < ipc.th.val.length)
    (h : capabilities.core.ipc.types.Ipc.reset ipc p = ok r) :
    r.space = ipc.space ∧ r.th.val = ipc.th.val.set p.val .Running ∧
    r.inbox.val = ipc.inbox.val.set p.val none ∧ r.reply_to.val = ipc.reply_to.val.set p.val none ∧
    r.next.val = ipc.next.val.set p.val none ∧ r.queues = ipc.queues := by
  unfold capabilities.core.ipc.types.Ipc.reset at h
  have hr : capabilities.core.ipc.types.Ipc.reach ipc p = ok ipc := by
    unfold capabilities.core.ipc.types.Ipc.reach
    simp only [lift, bind_tc_ok]
    have he := UScalar.add_equiv (UScalar.cast UScalarTy.Usize p) 1#usize
    cases hn : UScalar.cast UScalarTy.Usize p + 1#usize with
    | fail _ =>
      rw [hn] at he; exfalso; apply he
      simp only [UScalar.inBounds, cast_u32_usize]; scalar_tac
    | div => rw [hn] at he; exact he.elim
    | ok n =>
      rw [hn] at he; simp only [bind_tc_ok]
      have hnv : n.val = p.val + 1 := by rw [he.2.1, cast_u32_usize]; rfl
      rw [if_neg (by scalar_tac)]
  rw [hr] at h; simp only [bind_tc_ok, lift, alloc.vec.Vec.index_mut_slice_index] at h
  have c : (UScalar.cast .Usize p).val = p.val := cast_u32_usize p
  obtain ⟨⟨x1, f1⟩, e1, h⟩ := bind_ok_inv h
  obtain ⟨⟨x2, f2⟩, e2, h⟩ := bind_ok_inv h
  obtain ⟨⟨x3, f3⟩, e3, h⟩ := bind_ok_inv h
  obtain ⟨⟨x4, f4⟩, e4, h⟩ := bind_ok_inv h
  rw [(imu_ok_inv e1).2, (imu_ok_inv e2).2, (imu_ok_inv e3).2, (imu_ok_inv e4).2] at h
  cases h
  simp [alloc.vec.Vec.set, c]

set_option maxHeartbeats 2000000 in
/-- **What a leave does**, whether or not it closes: `Held` unchanged and no
    close, or `abandon` and `reset` of the thread give a state `hm` whose
    abstraction is `threadLeavePost`, and the leave either ends at `hm` or,
    for the last member, closes the table of the group from `hm`. -/
theorem leave_any (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32) (S : IpcShape h.ipc)
    (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (hpair : ReplyPair (absI kd base h.tables h.ipc h.clock) tid.val)
    (b : Bool) (hstep : capabilities.core.member.leave h group key tid = ok (b, h')) :
    (b = false ∧ h' = h) ∨ ∃ v2 h1 w i2,
      capabilities.core.outcome.abandon (memHeld h (h.members.set (UScalar.cast .Usize group) v2)) tid =
        ok h1 ∧
      capabilities.core.ipc.types.Ipc.reset h1.ipc tid = ok i2 ∧
      h1.tables = h.tables ∧ h1.clock = h.clock ∧
      absI kd (leaveBase base tid.val) h.tables
        { i2 with space := i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE }
        h.clock = Formal.Cap.threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val ∧
      ((b = false ∧ h' = lvHeld h1 w i2
          (i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE)) ∨
        (b = true ∧ capabilities.core.life.close (lvHeld h1 w i2
          (i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE)) group key =
            ok h')) := by
  unfold capabilities.core.member.leave at hstep
  obtain ⟨b0, eo, hstep⟩ := bind_ok_inv hstep
  cases b0
  · injection hstep with hstep; injection hstep with hb hh; exact Or.inl ⟨hb.symm, hh.symm⟩
  simp only [if_true, lift, bind_tc_ok] at hstep
  obtain ⟨v, e1, hstep⟩ := bind_ok_inv hstep
  obtain ⟨b1, e2, hstep⟩ := bind_ok_inv hstep
  cases b1
  · injection hstep with hstep; injection hstep with hb hh; exact Or.inl ⟨hb.symm, hh.symm⟩
  simp only [if_true, lift, bind_tc_ok, alloc.vec.Vec.index_mut_slice_index] at hstep
  have hm : (UScalar.cast .Usize group).val < h.members.val.length := by
    simp only [alloc.vec.Vec.index_slice_index] at e1
    unfold alloc.vec.Vec.index_usize at e1
    split at e1
    · cases e1
    · rename_i x hx; exact (List.getElem?_eq_some_iff.mp hx).1
  rw [imu_val _ _ hm] at hstep; simp only [bind_tc_ok] at hstep
  replace hstep : ((do
      let v2 ← alloc.vec.Vec.retain Global
        capabilities.core.member.leave.closure.Insts.CoreOpsFunctionFnMutTupleSharedU32Bool
        (h.members.val[(UScalar.cast .Usize group).val]'hm) tid
      let h1 ← capabilities.core.outcome.abandon (memHeld h (h.members.set (UScalar.cast .Usize group) v2)) tid
      let w ← capabilities.core.waits.Waits.unlist h1.waits tid
      let i2 ← capabilities.core.ipc.types.Ipc.reset h1.ipc tid
      let p ← i2.space.index_mut_usize (UScalar.cast .Usize tid)
      let v4 ← alloc.vec.Vec.index (core.slice.index.SliceIndexUsizeSlice (alloc.vec.Vec Std.U32))
        h1.members (UScalar.cast .Usize group)
      let b2 ← alloc.vec.Vec.is_empty Global v4
      if b2 = true then do
        let h2 ← capabilities.core.life.close (lvHeld h1 w i2 (p.2 capabilities.core.ipc.types.NO_TABLE)) group key
        ok (true, h2)
      else ok (false, lvHeld h1 w i2 (p.2 capabilities.core.ipc.types.NO_TABLE))) :
      Result (Bool × Held)) = ok (b, h') := hstep
  obtain ⟨v2, _, hstep⟩ := bind_ok_inv hstep
  obtain ⟨h1, ea, hstep⟩ := bind_ok_inv hstep
  obtain ⟨w, _, hstep⟩ := bind_ok_inv hstep
  obtain ⟨i2, er, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨x5, f5⟩, es, hstep⟩ := bind_ok_inv hstep
  obtain ⟨v4, _, hstep⟩ := bind_ok_inv hstep
  obtain ⟨b2, _, hstep⟩ := bind_ok_inv hstep
  have hcase : (b = false ∧ h' = lvHeld h1 w i2 (f5 capabilities.core.ipc.types.NO_TABLE)) ∨
      (b = true ∧ capabilities.core.life.close (lvHeld h1 w i2 (f5 capabilities.core.ipc.types.NO_TABLE))
        group key = ok h') := by
    split at hstep
    · obtain ⟨h2, ec, hstep⟩ := bind_ok_inv hstep
      injection hstep with hstep; injection hstep with hb hh; subst hb hh; exact Or.inr ⟨rfl, ec⟩
    · injection hstep with hstep; injection hstep with hb hh; exact Or.inl ⟨hb.symm, hh.symm⟩
  clear hstep
  obtain ⟨a1, a2, a3, a4, a5, a6, a7, -⟩ := abandon_ok (memHeld h (h.members.set (UScalar.cast .Usize group) v2)) h1 tid S ht ea
  simp only [memHeld] at a1 a2 a3 a4 a5 a6 a7
  have hth1 : tid.val < h1.ipc.th.val.length := by rw [a7]; simp [relTh]; split <;> simp [ht]
  obtain ⟨r1, r2, r3, r4, -, -⟩ := reset_ok2 h1.ipc tid i2 hth1 er
  rw [(imu_ok_inv es).2] at hcase
  right
  have e : absI kd (leaveBase base tid.val) h.tables
      { i2 with space := i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE } h.clock =
      Formal.Cap.threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val := by
    unfold absI abs leaveBase Formal.Cap.threadLeavePost
    congr 1
    simp only [ipcAbs]
    congr 1
    all_goals funext q
    · -- thread states
      have hL : h.ipc.th.val.length = h.ipc.reply_to.val.length := S.reply
      have hp1 := hpair.1 q
      rw [absI_ipc] at hp1; simp only [ipcAbs] at hp1
      obtain ⟨x, hx⟩ : ∃ x, h.ipc.reply_to.val[tid.val]? = some x :=
        ⟨_, List.getElem?_eq_getElem (by rw [← hL]; exact ht)⟩
      rw [hx] at hp1
      rw [r2, a7]
      by_cases hq : q = tid.val
      · subst hq
        rw [List.getElem?_set_self (by unfold relTh; split <;> simp [ht])]
        simp [tAbs]
      rw [List.getElem?_set_ne (Ne.symm hq)]
      unfold relTh; rw [List.getElem?_set_ne (Ne.symm hq)]
      by_cases hc : ∃ c : Std.U32, x = some c ∧ c.val = q
      · obtain ⟨c, rfl, hcq⟩ := hc
        have hA : (clrRt h.ipc.th.val h.ipc.reply_to.val tid.val tid)[tid.val]? = some (some c) := by
          by_contra hne
          obtain ⟨⟨s0, _, _, hr⟩, _⟩ := clr_diff _ _ _ _ _ (by rw [hx]; exact hne)
          rw [hx] at hr; injection hr with hr; injection hr with hr
          subst hr; exact hq hcq.symm
        have hcl : c.val < h.ipc.th.val.length := S.owed tid.val c hx
        have hw := hp1.mpr (by simp [hcq])
        subst hcq
        rw [hA]; dsimp only
        rw [List.getElem?_set_self hcl]
        rw [if_pos (Or.inr hw)]; rfl
      · have hnw : ¬ (match h.ipc.th.val[q]? with | some x => tAbs x | none => base.ipc.th q) =
            Formal.Cap.TState.replyWait tid.val := by
          intro hw; apply hc
          have := hp1.mp hw
          rcases x with _ | c
          · simp at this
          · exact ⟨c, rfl, by simpa using this⟩
        rw [if_neg (by rintro (h0 | h0); exact hq h0; exact hnw h0)]
        rcases hA : (clrRt h.ipc.th.val h.ipc.reply_to.val tid.val tid)[tid.val]? with _ | _ | c'
        · rfl
        · rfl
        · dsimp only
          have := clr_get _ _ _ _ _ _ hA
          rw [hx] at this; injection this with this; subst this
          have hne : c'.val ≠ q := fun e0 => hc ⟨c', rfl, e0⟩
          rw [List.getElem?_set_ne hne]
    · -- deliveries
      have hL : h.ipc.th.val.length = h.ipc.inbox.val.length := S.inbox
      rw [r3, a5]; unfold Formal.Cap.setF
      by_cases hq : q = tid.val
      · subst hq
        have hl : tid.val < h.ipc.inbox.val.length := by rw [← hL]; exact ht
        simp [List.getElem?_set_self, hl]
      · rw [if_neg hq, List.getElem?_set_ne (Ne.symm hq), List.getElem?_set_ne (Ne.symm hq)]
    · -- reply slots
      have hL : h.ipc.th.val.length = h.ipc.reply_to.val.length := S.reply
      rw [r4, a6]
      by_cases hq : q = tid.val
      · subst hq
        have hl : tid.val < (clrRt h.ipc.th.val h.ipc.reply_to.val tid.val tid).length := by
          rw [clr_length, ← hL]; exact ht
        rw [List.getElem?_set_self (by simpa using hl)]
        simp
      rw [List.getElem?_set_ne (Ne.symm hq), List.getElem?_set_ne (Ne.symm hq)]
      by_cases heq : (clrRt h.ipc.th.val h.ipc.reply_to.val tid.val tid)[q]? = h.ipc.reply_to.val[q]?
      · rw [heq]
        have hnot : ¬ (match h.ipc.reply_to.val[q]? with
            | some x => Option.map (fun x => x.val) x | none => base.ipc.replyTo q) = some tid.val := by
          intro hr
          have hw := hpair.2 q (by rw [absI_ipc]; exact hr)
          rw [absI_ipc] at hw; simp only [ipcAbs] at hw
          rw [List.getElem?_eq_getElem ht] at hw
          generalize hy : h.ipc.th.val[tid.val] = y at hw
          cases y with
          | ReplyWait s0 =>
            simp only [tAbs] at hw
            injection hw with hw
            rcases hrq : h.ipc.reply_to.val[q]? with _ | z
            · rw [hrq] at hr
              have hge : h.ipc.th.length ≤ q := by
                have := List.getElem?_eq_none_iff.mp hrq
                show h.ipc.th.val.length ≤ q; omega
              rw [(hpast q hge).2] at hr; cases hr
            · rw [hrq] at hr
              rcases z with _ | c
              · cases hr
              · simp only [Option.map_some] at hr
                injection hr with hr
                have hct : c = tid := UScalar.eq_of_val_eq hr
                rw [hct] at hrq
                have hs : h.ipc.th.val[tid.val]? = some (.ReplyWait s0) := by
                  rw [List.getElem?_eq_getElem ht, hy]
                have hit := clr_hit _ _ _ _ s0 hs (by rw [hw, hrq])
                rw [hw] at hit
                rw [hit, hrq] at heq; cases heq
          | Running => simp [tAbs] at hw
          | SendBlocked _ _ _ _ _ => simp [tAbs] at hw
          | RecvBlocked _ _ _ => simp [tAbs] at hw
        rw [if_neg (by rintro (h0 | h0); exact hq h0; exact hnot h0)]
      · obtain ⟨⟨s0, _, _, hr⟩, hcn⟩ := clr_diff _ _ _ _ _ heq
        rw [hcn]
        rw [if_pos (Or.inr (by rw [hr]; rfl))]
        rfl
    · -- tables
      rw [r1, a4]
      simp only [alloc.vec.Vec.set, cast_u32_usize]
      unfold Formal.Cap.setF
      by_cases hq : q = tid.val
      · subst hq
        have hl : tid.val < h.ipc.space.val.length := by
          have : h.ipc.th.val.length = h.ipc.space.val.length := S.space
          rw [← this]; exact ht
        rw [List.getElem?_set_self hl, if_pos rfl]
        dsimp only
        unfold spaceAbs; rw [if_pos ⟨hn, rfl⟩]
      · rw [if_neg hq, List.getElem?_set_ne (Ne.symm hq)]
  exact ⟨v2, h1, w, i2, ea, er, a1, a2, e, hcase⟩

set_option maxHeartbeats 2000000 in
/-- **What a leave of a non-last member does**: `Held` unchanged, or the
    abstract state moved to `threadLeavePost`. -/
theorem leave_post (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32) (S : IpcShape h.ipc)
    (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (hpair : ReplyPair (absI kd base h.tables h.ipc h.clock) tid.val)
    (hstep : capabilities.core.member.leave h group key tid = ok (false, h')) :
    h' = h ∨ absI kd (leaveBase base tid.val) h'.tables h'.ipc h'.clock =
      Formal.Cap.threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val := by
  rcases leave_any kd base h h' group key tid S ht hn hpast hpair false hstep with
    ⟨-, e⟩ | ⟨v2, h1, w, i2, -, -, a1, a2, e, ⟨-, hh⟩ | ⟨hb, -⟩⟩
  · exact Or.inl e
  · right; subst hh; simp only [lvHeld]; rw [a1, a2]; exact e
  · cases hb

/-- **A member thread leaving refines `Step.threadLeave`**: a leave of a
    member that is neither the last nor the leader. -/
theorem leave_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32) (S : IpcShape h.ipc)
    (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (hsp : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val ≠ tid.val)
    (hpair : ReplyPair (absI kd base h.tables h.ipc h.clock) tid.val)
    (hstep : capabilities.core.member.leave h group key tid = ok (false, h')) :
    h' = h ∨ Formal.Cap.Step P (absI kd base h.tables h.ipc h.clock)
      (absI kd (leaveBase base tid.val) h'.tables h'.ipc h'.clock) := by
  rcases leave_post kd base h h' group key tid S ht hn hpast hpair hstep with e | e
  · exact Or.inl e
  · right; rw [e]; exact Formal.Cap.Step.threadLeave _ _ hsp

/-- **The leader leaving while members remain refines
    `Step.threadLeaveLeader`**: the table stays live for the members, and
    the thread state of the leader is reset as for any thread that ends. -/
theorem leave_leader_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (hlead : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val = tid.val)
    (hlive : (absI kd base h.tables h.ipc h.clock).maskOf tid.val ≠ none)
    (hpair : ReplyPair (absI kd base h.tables h.ipc h.clock) tid.val)
    (hstep : capabilities.core.member.leave h group key tid = ok (false, h')) :
    h' = h ∨ Formal.Cap.Step P (absI kd base h.tables h.ipc h.clock)
      (absI kd (leaveBase base tid.val) h'.tables h'.ipc h'.clock) := by
  rcases leave_post kd base h h' group key tid S ht hn hpast hpair hstep with e | e
  · exact Or.inl e
  · right; rw [e]; exact Formal.Cap.Step.threadLeaveLeader _ _ hlead hlive

#print axioms leave_refines
#print axioms leave_leader_refines

end NonosExtraction.CapCoreView
