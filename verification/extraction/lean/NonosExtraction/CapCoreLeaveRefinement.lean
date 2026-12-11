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
  That every step keeps the pairing is a further target, so this row counts
  as refined under ReplyPair.
- `hsp`: the leaver is not the leader of the process. A leader leaving while
  other threads remain has no specification step (`threadLeave` needs
  `space t ≠ t`); that case waits on a specification decision.
- `ht`, `hn`, `hpast`: the leaver is inside the per-thread vectors, no table
  sits at `NO_TABLE`, and the base reads past the vectors as running with no
  owed reply.

`Waits::unlist` reaches `BTreeMap::remove`, the blanket `Borrow::borrow` and
`Vec::is_empty`, all opaque and registered (verification/extraction/
assumptions/library-calls.md); the statement is about a `leave` that
returns, and no premise or conclusion reads what they return.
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

/-- Reset of a thread already inside the vectors: nothing grows. -/
theorem reset_in (ipc : Ipc) (p : Std.U32) (r : Ipc)
    (L1 : ipc.th.val.length = ipc.next.val.length) (L2 : ipc.th.val.length = ipc.inbox.val.length)
    (L3 : ipc.th.val.length = ipc.reply_to.val.length) (hp : p.val < ipc.th.val.length)
    (h : capabilities.core.ipc.types.Ipc.reset ipc p = ok r) :
    r.space = ipc.space ∧
    r.th = ipc.th.set (UScalar.cast .Usize p) .Running ∧
    r.inbox = ipc.inbox.set (UScalar.cast .Usize p) none ∧
    r.reply_to = ipc.reply_to.set (UScalar.cast .Usize p) none := by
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
  obtain ⟨x1, e1⟩ := imu_eq ipc.th _ (show (UScalar.cast .Usize p).val < ipc.th.val.length by rw [c]; exact hp)
  obtain ⟨x2, e2⟩ := imu_eq ipc.next _ (show (UScalar.cast .Usize p).val < ipc.next.val.length by rw [c]; omega)
  obtain ⟨x3, e3⟩ := imu_eq ipc.inbox _ (show (UScalar.cast .Usize p).val < ipc.inbox.val.length by rw [c]; omega)
  obtain ⟨x4, e4⟩ := imu_eq ipc.reply_to _ (show (UScalar.cast .Usize p).val < ipc.reply_to.val.length by rw [c]; omega)
  rw [e1, e2, e3, e4] at h; simp only [bind_tc_ok] at h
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
        ((clrRt h.ipc.th.val h.ipc.reply_to.val tid.val tid)[tid.val]?) tid.val := by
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
      i1.reply_to.val = clrRt h.ipc.th.val h.ipc.reply_to.val tid.val tid := by
    have hx : h.ipc.th.val[tid.val]? = some (h.ipc.th.val[(UScalar.cast .Usize tid).val]'(by scalar_tac)) := by
      rw [List.getElem?_eq_getElem (by scalar_tac)]; simp [cast_u32_usize]
    revert hM hx
    generalize (h.ipc.th.val[(UScalar.cast .Usize tid).val]'(by scalar_tac)) = x0
    intro hM hx
    cases x0 with
    | Running => cases hM; exact ⟨rfl, rfl, rfl, by unfold clrRt; rw [hx]⟩
    | SendBlocked ep a b c d =>
      obtain ⟨u1, u2, u3, u4⟩ := unlink_keeps _ _ _ _ hM
      exact ⟨u1, u2, u3, by unfold clrRt; rw [hx]; rw [u4]⟩
    | RecvBlocked ep a b =>
      obtain ⟨u1, u2, u3, u4⟩ := unlink_keeps _ _ _ _ hM
      exact ⟨u1, u2, u3, by unfold clrRt; rw [hx]; rw [u4]⟩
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
        cases hM; exact ⟨rfl, rfl, rfl, by simp [alloc.vec.Vec.set, cast_u32_usize]⟩
      · rw [if_neg hc]
        simp only [hc, decide_false, Bool.false_eq_true, if_false, bind_tc_ok] at hM
        cases hM; exact ⟨rfl, rfl, rfl, rfl⟩
  obtain ⟨g1, g2, g3, g4⟩ := hi1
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
      h1.ipc.th.val = v.val.set tid.val .Running := by
    intro v hv hT
    rw [imu_val _ _ (show (UScalar.cast .Usize tid).val < v.val.length by rw [hv]; exact hth1), imu_val _ _ hin1] at hT
    simp only [bind_tc_ok] at hT
    obtain ⟨w, _, hT⟩ := bind_ok_inv hT
    cases hT
    refine ⟨rfl, rfl, rfl, g2, ?_, ?_, ?_⟩ <;> simp [abHeld, alloc.vec.Vec.set, c, g3, g4]
  rcases o0 with _ | x
  · simp only [bind_tc_ok] at hT
    have := fin i1.th rfl hT
    refine ⟨this.1, this.2.1, this.2.2.1, this.2.2.2.1, this.2.2.2.2.1, this.2.2.2.2.2.1, ?_⟩
    rw [this.2.2.2.2.2.2]; unfold relTh; rw [ho, g1]
  · have hx : x.val < i1.th.val.length := by
      rw [g1]; exact S.owed tid.val x (clr_get _ _ _ _ _ _ ho)
    have cx : (UScalar.cast .Usize x).val = x.val := cast_u32_usize x
    simp only at hT
    rw [imu_val _ _ (show (UScalar.cast .Usize x).val < i1.th.val.length by rw [cx]; exact hx)] at hT
    simp only [bind_tc_ok] at hT
    have := fin _ (by simp [alloc.vec.Vec.set]) hT
    refine ⟨this.1, this.2.1, this.2.2.1, this.2.2.2.1, this.2.2.2.2.1, this.2.2.2.2.2.1, ?_⟩
    rw [this.2.2.2.2.2.2]; unfold relTh; rw [ho]; simp [alloc.vec.Vec.set, cx, g1]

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
    refuses `OwesReply`); that its steps keep this pairing is a further target. -/
def ReplyPair (s : Formal.Cap.St) (t : Nat) : Prop :=
  (∀ q, s.ipc.th q = .replyWait t ↔ s.ipc.replyTo t = some q) ∧
  (∀ q, s.ipc.replyTo q = some t → s.ipc.th t = .replyWait q)

def memHeld (h : Held) (m : alloc.vec.Vec (alloc.vec.Vec Std.U32)) : Held := { h with members := m }

theorem reset_ok2 (ipc : Ipc) (p : Std.U32) (r : Ipc) (hp : p.val < ipc.th.val.length)
    (h : capabilities.core.ipc.types.Ipc.reset ipc p = ok r) :
    r.space = ipc.space ∧ r.th.val = ipc.th.val.set p.val .Running ∧
    r.inbox.val = ipc.inbox.val.set p.val none ∧ r.reply_to.val = ipc.reply_to.val.set p.val none := by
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
  unfold capabilities.core.member.leave at hstep
  obtain ⟨b, eo, hstep⟩ := bind_ok_inv hstep
  cases b
  · simp at hstep; exact Or.inl hstep.symm
  simp only [if_true, lift, bind_tc_ok] at hstep
  obtain ⟨v, e1, hstep⟩ := bind_ok_inv hstep
  obtain ⟨b1, e2, hstep⟩ := bind_ok_inv hstep
  cases b1
  · simp at hstep; exact Or.inl hstep.symm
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
      Result (Bool × Held)) = ok (false, h') := hstep
  obtain ⟨v2, _, hstep⟩ := bind_ok_inv hstep
  obtain ⟨h1, ea, hstep⟩ := bind_ok_inv hstep
  obtain ⟨w, _, hstep⟩ := bind_ok_inv hstep
  obtain ⟨i2, er, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨x5, f5⟩, es, hstep⟩ := bind_ok_inv hstep
  obtain ⟨v4, _, hstep⟩ := bind_ok_inv hstep
  obtain ⟨b2, _, hstep⟩ := bind_ok_inv hstep
  have hh' : h' = lvHeld h1 w i2 (f5 capabilities.core.ipc.types.NO_TABLE) := by
    split at hstep
    · obtain ⟨_, _, hstep⟩ := bind_ok_inv hstep; cases hstep
    · injection hstep with hstep; injection hstep with _ hstep; exact hstep.symm
  clear hstep
  subst hh'
  obtain ⟨a1, a2, a3, a4, a5, a6, a7⟩ := abandon_ok (memHeld h (h.members.set (UScalar.cast .Usize group) v2)) h1 tid S ht ea
  simp only [memHeld] at a1 a2 a3 a4 a5 a6 a7
  have hth1 : tid.val < h1.ipc.th.val.length := by rw [a7]; simp [relTh]; split <;> simp [ht]
  obtain ⟨r1, r2, r3, r4⟩ := reset_ok2 h1.ipc tid i2 hth1 er
  rw [(imu_ok_inv es).2]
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
  have st := Formal.Cap.Step.threadLeave (P := P) _ _ hsp
  rw [← e] at st
  simp only [lvHeld]; rw [a1, a2]; exact st

#print axioms leave_refines

end NonosExtraction.CapCoreView
