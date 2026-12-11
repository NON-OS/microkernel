/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**What `abandon` does to the IPC state**, on the extracted code of
`src/capabilities/core/outcome.rs` (`abandon`) and `ipc/cancel.rs`
(`unlink`). `abandon_ok` states it for a thread inside the per-thread
vectors: the thread runs and holds no delivery or owed reply, the caller
its reply slot names runs, and the server it waits on owes it nothing
when that server slot names it (`clrRt`, `relTh`); the tables, clock,
members and table assignments are untouched. `unlink_keeps`: unlinking a
thread from a queue changes only the queue links. The leave refinement
(`CapCoreLeaveRefinement.lean`) builds on these.
-/

import NonosExtraction.CapCoreMemberRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false
set_option linter.unusedSimpArgs false
namespace NonosExtraction.CapCoreView

theorem bind_ok_inv {α β : Type} {m : Result α} {f : α → Result β} {y : β}
    (h : Std.bind m f = ok y) : ∃ x, m = ok x ∧ f x = ok y := by
  cases m with
  | ok x => exact ⟨x, rfl, h⟩
  | fail _ => cases h
  | div => cases h

theorem imu_val {α : Type} (v : alloc.vec.Vec α) (i : Std.Usize) (h : i.val < v.length) :
    v.index_mut_usize i = ok (v.val[i.val]'h, v.set i) := by
  unfold alloc.vec.Vec.index_mut_usize
  rw [iu_eq _ _ h]

/-- `h` with the waits and the thread state, deliveries and reply slots `abandon` leaves. -/
def abHeld (h : Held) (w : capabilities.core.waits.Waits) (i1 : Ipc) (th : alloc.vec.Vec TSt)
    (inbox : alloc.vec.Vec (Option capabilities.core.ipc.types.Delivered))
    (rt : alloc.vec.Vec (Option Std.U32)) : Held :=
  { h with waits := w, ipc := { i1 with th := th, inbox := inbox, reply_to := rt } }

/-- Unlinking a thread from an endpoint queue changes only the queue links. -/
theorem unlink_keeps (ipc : Ipc) (ep : Std.U64) (p : Std.U32) (r : Ipc)
    (h : capabilities.core.ipc.cancel.unlink ipc ep p = ok r) :
    r.th = ipc.th ∧ r.space = ipc.space ∧ r.inbox = ipc.inbox ∧ r.reply_to = ipc.reply_to := by
  unfold capabilities.core.ipc.cancel.unlink at h
  cases e : capabilities.core.ipc.types.ix ep with
  | fail _ => rw [e] at h; cases h
  | div => rw [e] at h; cases h
  | ok i =>
  rw [e] at h; simp only [bind_tc_ok] at h
  split at h
  · cases h; exact ⟨rfl, rfl, rfl, rfl⟩
  · cases e2 : alloc.vec.Vec.index (core.slice.index.SliceIndexUsizeSlice
        capabilities.core.ipc.types.Queue) ipc.queues i with
    | fail _ => rw [e2] at h; cases h
    | div => rw [e2] at h; cases h
    | ok q =>
    rw [e2] at h; simp only [bind_tc_ok] at h
    cases e3 : capabilities.core.ipc.cancel.unlink_loop q.head ipc.next ipc.queues ep p none with
    | fail _ => rw [e3] at h; cases h
    | div => rw [e3] at h; cases h
    | ok vv =>
    rw [e3] at h; simp only [bind_tc_ok] at h
    cases h; exact ⟨rfl, rfl, rfl, rfl⟩

/-- The reply slots after `abandon` first half: when `t` waits on a reply
    from `s` and `s` owes it to `t`, `s` owes nothing. -/
def clrRt (th : List TSt) (rt : List (Option Std.U32)) (t : Nat) (tid : Std.U32) :
    List (Option Std.U32) :=
  match th[t]? with
  | some (.ReplyWait s) => if rt[s.val]? = some (some tid) then rt.set s.val none else rt
  | _ => rt

/-- The thread states after `abandon`: the caller `t` owed a reply runs, then `t` runs. -/
def relTh (th : List TSt) (o : Option (Option Std.U32)) (t : Nat) : List TSt :=
  (match o with | some (some c) => th.set c.val .Running | _ => th).set t .Running

theorem clr_get (th : List TSt) (rt : List (Option Std.U32)) (t q : Nat) (tid x : Std.U32)
    (h : (clrRt th rt t tid)[q]? = some (some x)) : rt[q]? = some (some x) := by
  unfold clrRt at h
  split at h
  · split at h
    · rename_i s _ _
      by_cases hq : q = s.val
      · subst hq
        by_cases hl : s.val < rt.length
        · simp [List.getElem?_set_self hl] at h
        · simp [List.set_eq_of_length_le (Nat.le_of_not_lt hl)] at h; exact h
      · rwa [List.getElem?_set_ne (Ne.symm hq)] at h
    · exact h
  · exact h

theorem clr_diff (th : List TSt) (rt : List (Option Std.U32)) (t q : Nat) (tid : Std.U32)
    (h : (clrRt th rt t tid)[q]? ≠ rt[q]?) :
    (∃ s : Std.U32, th[t]? = some (.ReplyWait s) ∧ s.val = q ∧ rt[q]? = some (some tid)) ∧
    (clrRt th rt t tid)[q]? = some none := by
  unfold clrRt at h ⊢
  split at h
  · rename_i s hs
    rw [hs]
    split at h
    · rename_i hc
      by_cases hq : q = s.val
      · subst hq
        have hl : s.val < rt.length := lt_of_getElem?_some hc
        rw [if_pos hc]
        exact ⟨⟨s, rfl, rfl, hc⟩, by simp [List.getElem?_set_self hl]⟩
      · rw [List.getElem?_set_ne (Ne.symm hq)] at h; exact absurd rfl h
    · exact absurd rfl h
  · exact absurd rfl h

theorem clr_hit (th : List TSt) (rt : List (Option Std.U32)) (t : Nat) (tid s : Std.U32)
    (hs : th[t]? = some (.ReplyWait s)) (hr : rt[s.val]? = some (some tid)) :
    (clrRt th rt t tid)[s.val]? = some none := by
  unfold clrRt; rw [hs]; dsimp only; rw [if_pos hr]
  simp [List.getElem?_set_self (lt_of_getElem?_some hr)]

theorem clr_length (th : List TSt) (rt : List (Option Std.U32)) (t : Nat) (tid : Std.U32) :
    (clrRt th rt t tid).length = rt.length := by
  unfold clrRt; split <;> (try split) <;> simp

theorem abandon_ok (h h1 : Held) (tid : Std.U32) (S : IpcShape h.ipc)
    (ht : tid.val < h.ipc.th.val.length)
    (e : capabilities.core.outcome.abandon h tid = ok h1) :
    h1.tables = h.tables ∧ h1.clock = h.clock ∧ h1.members = h.members ∧
      h1.ipc.space = h.ipc.space ∧
      h1.ipc.inbox.val = h.ipc.inbox.val.set tid.val none ∧
      h1.ipc.reply_to.val = (clrRt h.ipc.th.val h.ipc.reply_to.val tid.val tid).set tid.val none ∧
      h1.ipc.th.val = relTh h.ipc.th.val
        ((clrRt h.ipc.th.val h.ipc.reply_to.val tid.val tid)[tid.val]?) tid.val ∧
      (h1.ipc.next = h.ipc.next ∧ h1.ipc.queues = h.ipc.queues ∨
        ∃ ep u, capabilities.core.ipc.cancel.unlink h.ipc ep tid = ok u ∧
          h1.ipc.next = u.next ∧ h1.ipc.queues = u.queues) := by
  unfold capabilities.core.outcome.abandon at e
  simp only [lift, bind_tc_ok] at e
  rw [if_neg (by scalar_tac)] at e
  simp only [alloc.vec.Vec.index_slice_index] at e
  rw [iu_eq _ _ (by scalar_tac)] at e
  simp only [bind_tc_ok] at e
  obtain ⟨i1, hM, hT⟩ := bind_ok_inv e
  clear e
  have L1 : h.ipc.th.val.length = h.ipc.inbox.val.length := S.inbox
  have L2 : h.ipc.th.val.length = h.ipc.reply_to.val.length := S.reply
  have L3 : h.ipc.th.val.length = h.ipc.space.val.length := S.space
  -- the first half: i1 keeps th, space and inbox, and its reply slots are clrRt
  have hi1 : i1.th = h.ipc.th ∧ i1.space = h.ipc.space ∧ i1.inbox = h.ipc.inbox ∧
      i1.reply_to.val = clrRt h.ipc.th.val h.ipc.reply_to.val tid.val tid ∧
      (i1.next = h.ipc.next ∧ i1.queues = h.ipc.queues ∨
        ∃ ep u, capabilities.core.ipc.cancel.unlink h.ipc ep tid = ok u ∧
          i1.next = u.next ∧ i1.queues = u.queues) := by
    have hx : h.ipc.th.val[tid.val]? = some (h.ipc.th.val[(UScalar.cast .Usize tid).val]'(by scalar_tac)) := by
      rw [List.getElem?_eq_getElem (by scalar_tac)]; simp [cast_u32_usize]
    revert hM hx
    generalize (h.ipc.th.val[(UScalar.cast .Usize tid).val]'(by scalar_tac)) = x0
    intro hM hx
    cases x0 with
    | Running => cases hM; exact ⟨rfl, rfl, rfl, by unfold clrRt; rw [hx], Or.inl ⟨rfl, rfl⟩⟩
    | SendBlocked ep a b c d =>
      obtain ⟨u1, u2, u3, u4⟩ := unlink_keeps _ _ _ _ hM
      exact ⟨u1, u2, u3, by unfold clrRt; rw [hx]; rw [u4], Or.inr ⟨_, _, hM, rfl, rfl⟩⟩
    | RecvBlocked ep a b =>
      obtain ⟨u1, u2, u3, u4⟩ := unlink_keeps _ _ _ _ hM
      exact ⟨u1, u2, u3, by unfold clrRt; rw [hx]; rw [u4], Or.inr ⟨_, _, hM, rfl, rfl⟩⟩
    | ReplyWait server =>
      obtain ⟨o, hg, hM⟩ := bind_ok_inv hM
      simp [core.slice.Slice.get, core.slice.index.SliceIndexUsizeSlice, alloc.vec.Vec.deref] at hg
      obtain ⟨b, hb, hM⟩ := bind_ok_inv hM
      simp [core.option.Option.Insts.CoreCmpPartialEqOption.eq, core.cmp.PartialEqShared,
        core.option.Option.Insts.CoreCmpPartialEqOption, core.cmp.PartialEqU32] at hb
      subst hg
      have hbv : b = decide ((↑h.ipc.reply_to : List (Option Std.U32))[server.val]? = some (some tid)) := by
        revert hb
        generalize (↑h.ipc.reply_to : List (Option Std.U32))[server.val]? = o
        rcases o with _ | _ | x
        · intro hb; cases hb; rfl
        · intro hb; cases hb; rfl
        · intro hb; injection hb with hb; subst hb; simp
      subst hbv
      unfold clrRt; rw [hx]; dsimp only
      by_cases hc : (↑h.ipc.reply_to : List (Option Std.U32))[server.val]? = some (some tid)
      · rw [if_pos hc]
        simp only [hc, decide_true, if_true, alloc.vec.Vec.index_mut_slice_index] at hM
        have hs : (UScalar.cast .Usize server).val < h.ipc.reply_to.val.length := by
          rw [cast_u32_usize]; exact lt_of_getElem?_some hc
        obtain ⟨x5, e5⟩ := imu_eq _ _ hs
        rw [e5] at hM; simp only [bind_tc_ok] at hM
        cases hM; exact ⟨rfl, rfl, rfl, by simp [alloc.vec.Vec.set, cast_u32_usize], Or.inl ⟨rfl, rfl⟩⟩
      · rw [if_neg hc]
        simp only [hc, decide_false, Bool.false_eq_true, if_false, bind_tc_ok] at hM
        cases hM; exact ⟨rfl, rfl, rfl, rfl, Or.inl ⟨rfl, rfl⟩⟩
  obtain ⟨g1, g2, g3, g4, g5⟩ := hi1
  simp only [alloc.vec.Vec.index_mut_slice_index] at hT
  have c : (UScalar.cast .Usize tid).val = tid.val := cast_u32_usize tid
  have hrl : (UScalar.cast .Usize tid).val < i1.reply_to.val.length := by
    rw [c, g4]; unfold clrRt; split <;> (try split) <;> simp [← L2, ht]
  rw [imu_val _ _ hrl] at hT; simp only [bind_tc_ok] at hT
  replace hT : (do
      let v ← (match (i1.reply_to.val[(UScalar.cast .Usize tid).val]'hrl) with
        | none => ok i1.th
        | some c => do
          let p ← i1.th.index_mut_usize (UScalar.cast UScalarTy.Usize c)
          ok (p.2 capabilities.core.ipc.types.TState.Running))
      let p1 ← v.index_mut_usize (UScalar.cast UScalarTy.Usize tid)
      let p2 ← i1.inbox.index_mut_usize (UScalar.cast UScalarTy.Usize tid)
      let w ← h.waits.clear tid
      ok (abHeld h w i1 (p1.2 capabilities.core.ipc.types.TState.Running) (p2.2 none)
        (i1.reply_to.set (UScalar.cast .Usize tid) none)) : Result Held) = ok h1 := hT
  have ho : (clrRt h.ipc.th.val h.ipc.reply_to.val tid.val tid)[tid.val]? =
      some (i1.reply_to.val[(UScalar.cast .Usize tid).val]'hrl) := by
    rw [← g4, ← c]; exact List.getElem?_eq_getElem hrl
  have hth1 : (UScalar.cast .Usize tid).val < i1.th.val.length := by rw [g1, c]; exact ht
  have hin1 : (UScalar.cast .Usize tid).val < i1.inbox.val.length := by rw [g3, c, ← L1]; exact ht
  revert hT ho
  generalize (i1.reply_to.val[(UScalar.cast .Usize tid).val]'hrl) = o0
  intro hT ho
  have fin : ∀ (v : alloc.vec.Vec TSt), v.val.length = i1.th.val.length →
      ((do
        let p1 ← v.index_mut_usize (UScalar.cast UScalarTy.Usize tid)
        let p2 ← i1.inbox.index_mut_usize (UScalar.cast UScalarTy.Usize tid)
        let w ← h.waits.clear tid
        ok (abHeld h w i1 (p1.2 capabilities.core.ipc.types.TState.Running) (p2.2 none)
          (i1.reply_to.set (UScalar.cast .Usize tid) none)) : Result Held) = ok h1) →
      h1.tables = h.tables ∧ h1.clock = h.clock ∧ h1.members = h.members ∧
      h1.ipc.space = h.ipc.space ∧ h1.ipc.inbox.val = h.ipc.inbox.val.set tid.val none ∧
      h1.ipc.reply_to.val = (clrRt h.ipc.th.val h.ipc.reply_to.val tid.val tid).set tid.val none ∧
      h1.ipc.th.val = v.val.set tid.val .Running ∧ h1.ipc.next = i1.next ∧
      h1.ipc.queues = i1.queues := by
    intro v hv hT
    rw [imu_val _ _ (show (UScalar.cast .Usize tid).val < v.val.length by rw [hv]; exact hth1), imu_val _ _ hin1] at hT
    simp only [bind_tc_ok] at hT
    obtain ⟨w, _, hT⟩ := bind_ok_inv hT
    cases hT
    refine ⟨rfl, rfl, rfl, g2, ?_, ?_, ?_, rfl, rfl⟩ <;> simp [abHeld, alloc.vec.Vec.set, c, g3, g4]
  rcases o0 with _ | x
  · simp only [bind_tc_ok] at hT
    obtain ⟨f1, f2, f3, f4, f5, f6, f7, f8, f9⟩ := fin i1.th rfl hT
    refine ⟨f1, f2, f3, f4, f5, f6, ?_, ?_⟩
    · rw [f7]; unfold relTh; rw [ho, g1]
    · rw [f8, f9]; exact g5
  · have hx : x.val < i1.th.val.length := by
      rw [g1]; exact S.owed tid.val x (clr_get _ _ _ _ _ _ ho)
    have cx : (UScalar.cast .Usize x).val = x.val := cast_u32_usize x
    simp only at hT
    rw [imu_val _ _ (show (UScalar.cast .Usize x).val < i1.th.val.length by rw [cx]; exact hx)] at hT
    simp only [bind_tc_ok] at hT
    obtain ⟨f1, f2, f3, f4, f5, f6, f7, f8, f9⟩ := fin _ (by simp [alloc.vec.Vec.set]) hT
    refine ⟨f1, f2, f3, f4, f5, f6, ?_, ?_⟩
    · rw [f7]; unfold relTh; rw [ho]; simp [alloc.vec.Vec.set, cx, g1]
    · rw [f8, f9]; exact g5


end NonosExtraction.CapCoreView
