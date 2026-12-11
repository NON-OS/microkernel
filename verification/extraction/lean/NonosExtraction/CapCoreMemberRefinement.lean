/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A thread joining refines `Formal.Cap.Step.threadJoin`**, on the extracted
code of `src/capabilities/core/member.rs` (`join`, with `Held`). A join that
the opener of the table asks for, of a thread not yet a member, leaves the
abstract state `threadJoinPost`: the thread acts on the table of the process,
runs, and holds no delivery, owed reply or waited bits. Any other join leaves
`Held` as it was. The clock does not move.

`Ipc::reach` grows the per-thread vectors to the thread; the entries it adds
read as the base reads past the vectors (`hpast`): running, no table
(`spaceAbs`), nothing delivered or owed. The bits a wait took are ghost state
of the base, written only by the wait refinement; `joinBase` clears them for
the joining thread. The kernel checks neither that the thread is `Fresh` nor
that the process `Acts`; both are premises. The statement is about a join that
returns: whether it can fail is a separate question. `Held` holds `Waits`,
whose maps are Aeneas opaque `BTreeMap` type (verification/assumptions/
lean-axioms-library.md); `join` reads neither map.
-/

import NonosExtraction.CapCoreCreateRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false
namespace NonosExtraction.CapCoreView

theorem getElem?_resize {α : Type} (l : List α) (n p : Nat) (x : α) (hl : l.length ≤ n) :
    (l.resize n x)[p]? = if p < l.length then l[p]? else if p < n then some x else none := by
  unfold List.resize
  simp only [ge_iff_le, Nat.zero_le, if_true, List.take_of_length_le hl]
  rw [List.getElem?_append]
  split
  · rfl
  · rename_i h; rw [List.getElem?_replicate]
    split <;> split <;> first | rfl | omega

/-- A vector grown to `n` entries with `x`, read at `q`. -/
def grown {α : Type} (l : List α) (n : Nat) (x : α) (q : Nat) : Option α :=
  if q < l.length then l[q]? else if q < n then some x else none

theorem resize_ok {α : Type} (c : core.clone.Clone α) (v : alloc.vec.Vec α) (n : Usize) (x : α)
    (hc : c.clone x = ok x) (hl : v.val.length < n.val) (r : alloc.vec.Vec α)
    (h : alloc.vec.Vec.resize c v n x = ok r) : ∀ q, r.val[q]? = grown v.val n.val x q := by
  unfold alloc.vec.Vec.resize at h
  rw [if_neg (by simp only [alloc.vec.Vec.length]; omega), hc] at h
  simp only [bind_tc_ok] at h
  cases h
  intro q; unfold grown; exact getElem?_resize _ _ _ _ (by omega)

theorem tstate_clone (x : TSt) : capabilities.core.ipc.types.TState.Insts.CoreCloneClone.clone x = ok x := by
  cases x <;> rfl

theorem reach_ok (ipc : Ipc) (p : Std.U32) (S : IpcShape ipc) (r : Ipc)
    (h : capabilities.core.ipc.types.Ipc.reach ipc p = ok r) :
    r.queues = ipc.queues ∧
    (∀ q, r.th.val[q]? = grown ipc.th.val (p.val + 1) .Running q) ∧
    (∀ q, r.space.val[q]? = grown ipc.space.val (p.val + 1) capabilities.core.ipc.types.NO_TABLE q) ∧
    (∀ q, r.next.val[q]? = grown ipc.next.val (p.val + 1) none q) ∧
    (∀ q, r.inbox.val[q]? = grown ipc.inbox.val (p.val + 1) none q) ∧
    (∀ q, r.reply_to.val[q]? = grown ipc.reply_to.val (p.val + 1) none q) := by
  unfold capabilities.core.ipc.types.Ipc.reach at h
  simp only [lift, bind_tc_ok] at h
  have he := UScalar.add_equiv (UScalar.cast UScalarTy.Usize p) 1#usize
  cases hn : UScalar.cast UScalarTy.Usize p + 1#usize with
  | fail _ => rw [hn] at h; cases h
  | div => rw [hn] at h; cases h
  | ok n =>
    rw [hn] at he h
    simp only [bind_tc_ok] at h
    have hnv : n.val = p.val + 1 := by rw [he.2.1, cast_u32_usize]; rfl
    have L1 : ipc.th.val.length = ipc.space.val.length := S.space
    have L2 : ipc.th.val.length = ipc.inbox.val.length := S.inbox
    have L3 : ipc.th.val.length = ipc.reply_to.val.length := S.reply
    have L4 : ipc.th.val.length = ipc.next.val.length := S.next
    split at h
    · rename_i hlt
      have hlt' : ipc.th.val.length < n.val := by scalar_tac
      cases e1 : alloc.vec.Vec.resize core.clone.CloneU32 ipc.space n capabilities.core.ipc.types.NO_TABLE with
      | fail _ => rw [e1] at h; cases h
      | div => rw [e1] at h; cases h
      | ok v =>
      rw [e1] at h; simp only [bind_tc_ok] at h
      cases e2 : alloc.vec.Vec.resize capabilities.core.ipc.types.TState.Insts.CoreCloneClone ipc.th n
          capabilities.core.ipc.types.TState.Running with
      | fail _ => rw [e2] at h; cases h
      | div => rw [e2] at h; cases h
      | ok v1 =>
      rw [e2] at h; simp only [bind_tc_ok] at h
      cases e3 : alloc.vec.Vec.resize (core.option.Option.Insts.CoreCloneClone core.clone.CloneU32) ipc.next n none with
      | fail _ => rw [e3] at h; cases h
      | div => rw [e3] at h; cases h
      | ok v2 =>
      rw [e3] at h; simp only [bind_tc_ok] at h
      cases e4 : alloc.vec.Vec.resize (core.option.Option.Insts.CoreCloneClone
          capabilities.core.ipc.types.Delivered.Insts.CoreCloneClone) ipc.inbox n none with
      | fail _ => rw [e4] at h; cases h
      | div => rw [e4] at h; cases h
      | ok v3 =>
      rw [e4] at h; simp only [bind_tc_ok] at h
      cases e5 : alloc.vec.Vec.resize (core.option.Option.Insts.CoreCloneClone core.clone.CloneU32) ipc.reply_to n none with
      | fail _ => rw [e5] at h; cases h
      | div => rw [e5] at h; cases h
      | ok v4 =>
      rw [e5] at h; cases h
      refine ⟨rfl, ?_, ?_, ?_, ?_, ?_⟩ <;> intro q <;> rw [← hnv]
      · exact resize_ok _ _ _ _ (tstate_clone _) hlt' _ e2 q
      · exact resize_ok _ _ _ _ rfl (by omega) _ e1 q
      · exact resize_ok _ _ _ _ rfl (by omega) _ e3 q
      · exact resize_ok _ _ _ _ rfl (by omega) _ e4 q
      · exact resize_ok _ _ _ _ rfl (by omega) _ e5 q
    · rename_i hge
      have hge' : n.val ≤ ipc.th.val.length := by scalar_tac
      cases h
      refine ⟨rfl, ?_, ?_, ?_, ?_, ?_⟩ <;> intro q <;> unfold grown <;> split <;> rename_i hq
      all_goals first | rfl | (rw [List.getElem?_eq_none (by omega)]; rw [if_neg (by omega)])

theorem grown_lt {α : Type} {l : List α} {n q : Nat} {x : α} {y : α} (h : grown l n x q = some y) :
    q < max l.length n := by
  unfold grown at h; split at h
  · omega
  · split at h
    · omega
    · cases h

theorem lt_of_getElem?_some {α : Type} {l : List α} {q : Nat} {y : α} (h : l[q]? = some y) : q < l.length :=
  (List.getElem?_eq_some_iff.mp h).1

theorem reset_ok (ipc : Ipc) (p : Std.U32) (S : IpcShape ipc) (r : Ipc)
    (h : capabilities.core.ipc.types.Ipc.reset ipc p = ok r) :
    r.queues = ipc.queues ∧
    (∀ q, r.th.val[q]? = if q = p.val then some .Running else grown ipc.th.val (p.val + 1) .Running q) ∧
    (∀ q, r.space.val[q]? = grown ipc.space.val (p.val + 1) capabilities.core.ipc.types.NO_TABLE q) ∧
    (∀ q, r.inbox.val[q]? = if q = p.val then some none else grown ipc.inbox.val (p.val + 1) none q) ∧
    (∀ q, r.reply_to.val[q]? = if q = p.val then some none else grown ipc.reply_to.val (p.val + 1) none q) := by
  unfold capabilities.core.ipc.types.Ipc.reset at h
  cases e : capabilities.core.ipc.types.Ipc.reach ipc p with
  | fail _ => rw [e] at h; cases h
  | div => rw [e] at h; cases h
  | ok s1 =>
  rw [e] at h
  obtain ⟨hq, hth, hsp, hnx, hin, hre⟩ := reach_ok ipc p S s1 e
  have own : ∀ {α : Type} (v : alloc.vec.Vec α) (l : List α) (x : α),
      (∀ q, v.val[q]? = grown l (p.val + 1) x q) → (UScalar.cast .Usize p).val < v.length := by
    intro α v l x hv
    have := hv p.val
    have hs : grown l (p.val + 1) x p.val ≠ none := by
      unfold grown; split
      · rename_i hl; simp [List.getElem?_eq_getElem hl]
      · rw [if_pos (by omega)]; simp
    rw [← this] at hs
    rw [cast_u32_usize]
    cases e : v.val[p.val]? with
    | none => exact absurd e hs
    | some _ => exact lt_of_getElem?_some e
  simp only [lift, bind_tc_ok, alloc.vec.Vec.index_mut_slice_index] at h
  obtain ⟨x1, e1⟩ := imu_eq _ _ (own _ _ _ hth)
  obtain ⟨x2, e2⟩ := imu_eq _ _ (own _ _ _ hnx)
  obtain ⟨x3, e3⟩ := imu_eq _ _ (own _ _ _ hin)
  obtain ⟨x4, e4⟩ := imu_eq _ _ (own _ _ _ hre)
  rw [e1, e2, e3, e4] at h
  simp only [bind_tc_ok] at h
  cases h
  refine ⟨hq, ?_, hsp, ?_, ?_⟩ <;> intro q <;>
    simp only [alloc.vec.Vec.set, cast_u32_usize]
  · rw [getElem?_set_nat _ _ _ _ (by have := own _ _ _ hth; rw [cast_u32_usize] at this; exact this)]
    split <;> simp_all
  · rw [getElem?_set_nat _ _ _ _ (by have := own _ _ _ hin; rw [cast_u32_usize] at this; exact this)]
    split <;> simp_all
  · rw [getElem?_set_nat _ _ _ _ (by have := own _ _ _ hre; rw [cast_u32_usize] at this; exact this)]
    split <;> simp_all

abbrev Held := capabilities.core.life.Held

theorem owned_live (h : Held) (g : Std.U32) (k : Std.Usize)
    (e : capabilities.core.life.Held.owned h g k = ok true) : liveB h.tables g = true := by
  unfold capabilities.core.life.Held.owned at e
  simp only [lift, bind_tc_ok] at e
  split at e
  · rename_i hlt
    have hl : g.val < h.tables.val.length := by scalar_tac
    simp only [alloc.vec.Vec.index_slice_index] at e
    rw [iu_eq _ _ (by rw [cast_u32_usize]; exact hl)] at e
    simp only [bind_tc_ok] at e
    split at e
    · rename_i hv; unfold liveB; rw [List.getElem?_eq_getElem hl]; simpa [cast_u32_usize] using hv
    · cases e
  · cases e

/-- `h` with the members, waits and IPC state `join` leaves. -/
def joinHeld (h : Held) (mem : alloc.vec.Vec (alloc.vec.Vec Std.U32)) (w : capabilities.core.waits.Waits)
    (i2 : Ipc) (sp : alloc.vec.Vec Std.U32) : Held :=
  { h with members := mem, waits := w, ipc := { i2 with space := sp } }

/-- The base after thread `t` joins: the bits its last wait took, a ghost
    only the wait refinement writes, are cleared, as `threadJoinPost` does. -/
def joinBase (base : Formal.Cap.St) (t : Nat) : Formal.Cap.St :=
  { base with ipc := { base.ipc with got := Formal.Cap.setF base.ipc.got t none } }

theorem join_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32) (S : IpcShape h.ipc)
    (hpast : ∀ p, h.ipc.th.length ≤ p → base.ipc.th p = .running ∧
      base.ipc.space p = spaceAbs h.tables.length p capabilities.core.ipc.types.NO_TABLE ∧
      base.ipc.inbox p = none ∧ base.ipc.replyTo p = none)
    (hfresh : Formal.Cap.Fresh (absI kd base h.tables h.ipc h.clock) tid.val)
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) group.val)
    (hstep : capabilities.core.member.join h group key tid = ok h') :
    h' = h ∨ Formal.Cap.Step P (absI kd base h.tables h.ipc h.clock)
      (absI kd (joinBase base tid.val) h'.tables h'.ipc h'.clock) := by
  unfold capabilities.core.member.join at hstep
  cases eo : capabilities.core.life.Held.owned h group key with
  | fail _ => rw [eo] at hstep; cases hstep
  | div => rw [eo] at hstep; cases hstep
  | ok b =>
  rw [eo] at hstep; simp only [bind_tc_ok] at hstep
  cases b
  · simp at hstep; exact Or.inl hstep.symm
  have hlive := owned_live h group key eo
  rw [if_pos rfl] at hstep
  simp only [lift, bind_tc_ok] at hstep
  cases e1 : alloc.vec.Vec.index (core.slice.index.SliceIndexUsizeSlice (alloc.vec.Vec Std.U32)) h.members (UScalar.cast .Usize group) with
  | fail _ => rw [e1] at hstep; cases hstep
  | div => rw [e1] at hstep; cases hstep
  | ok v =>
  rw [e1] at hstep; simp only [bind_tc_ok] at hstep
  cases e2 : core.slice.Slice.contains core.cmp.PartialEqU32 (alloc.vec.Vec.deref v) tid with
  | fail _ => rw [e2] at hstep; cases hstep
  | div => rw [e2] at hstep; cases hstep
  | ok b1 =>
  rw [e2] at hstep; simp only [bind_tc_ok] at hstep
  cases b1
  swap
  · simp at hstep; exact Or.inl hstep.symm
  simp only [Bool.false_eq_true, if_false] at hstep
  have hm : (UScalar.cast .Usize group).val < h.members.length := by
    simp only [alloc.vec.Vec.index_slice_index] at e1
    unfold alloc.vec.Vec.index_usize at e1
    split at e1
    · cases e1
    · rename_i x hx
      have := (List.getElem?_eq_some_iff.mp hx).1
      scalar_tac
  simp only [alloc.vec.Vec.index_mut_slice_index] at hstep
  obtain ⟨m1, e3⟩ := imu_eq _ _ hm
  rw [e3] at hstep
  simp only [Std.bind_tc_ok] at hstep
  replace hstep : ((do
      let v2 ← alloc.vec.Vec.push m1 tid
      let i2 ← capabilities.core.ipc.types.Ipc.reset h.ipc tid
      let p2 ← alloc.vec.Vec.index_mut_usize i2.space (UScalar.cast UScalarTy.Usize tid)
      let w ← capabilities.core.waits.Waits.reach h.waits tid
      let w1 ← capabilities.core.waits.Waits.clear w tid
      ok (joinHeld h (h.members.set (UScalar.cast UScalarTy.Usize group) v2) w1 i2 (p2.2 group))) : Result Held) = ok h' := hstep
  cases e4 : alloc.vec.Vec.push m1 tid with
  | fail _ => rw [e4] at hstep; cases hstep
  | div => rw [e4] at hstep; cases hstep
  | ok v2 =>
  rw [e4] at hstep; simp only [bind_tc_ok] at hstep
  cases e5 : capabilities.core.ipc.types.Ipc.reset h.ipc tid with
  | fail _ => rw [e5] at hstep; cases hstep
  | div => rw [e5] at hstep; cases hstep
  | ok i2 =>
  rw [e5] at hstep; simp only [bind_tc_ok] at hstep
  obtain ⟨hq, hth, hsp, hin, hre⟩ := reset_ok h.ipc tid S i2 e5
  have hts : (UScalar.cast .Usize tid).val < i2.space.length := by
    have := hsp tid.val
    have hs : grown h.ipc.space.val (tid.val + 1) capabilities.core.ipc.types.NO_TABLE tid.val ≠ none := by
      unfold grown; split
      · rename_i hl; simp [List.getElem?_eq_getElem hl]
      · rw [if_pos (by omega)]; simp
    rw [← this] at hs
    rw [cast_u32_usize]
    cases e : i2.space.val[tid.val]? with
    | none => exact absurd e hs
    | some _ => exact lt_of_getElem?_some e
  obtain ⟨x6, e6⟩ := imu_eq _ _ hts
  rw [e6] at hstep; simp only [bind_tc_ok] at hstep
  cases e7 : capabilities.core.waits.Waits.reach h.waits tid with
  | fail _ => rw [e7] at hstep; cases hstep
  | div => rw [e7] at hstep; cases hstep
  | ok w =>
  rw [e7] at hstep; simp only [bind_tc_ok] at hstep
  cases e8 : capabilities.core.waits.Waits.clear w tid with
  | fail _ => rw [e8] at hstep; cases hstep
  | div => rw [e8] at hstep; cases hstep
  | ok w1 =>
  rw [e8] at hstep; simp only [bind_tc_ok] at hstep
  cases hstep
  right
  have hgl : group.val < h.tables.length := lt_of_liveB hlive
  have e : absI kd (joinBase base tid.val) h.tables
      { i2 with space := i2.space.set (UScalar.cast .Usize tid) group } h.clock =
      Formal.Cap.threadJoinPost (absI kd base h.tables h.ipc h.clock) group.val tid.val := by
    unfold absI abs joinBase Formal.Cap.threadJoinPost
    congr 1
    simp only [ipcAbs]
    congr 1
    all_goals funext q
    all_goals unfold Formal.Cap.setF
    · rw [hth q]; unfold grown
      by_cases hq : q = tid.val
      · simp [hq, tAbs]
      · simp only [if_neg hq]
        by_cases hl : q < h.ipc.th.val.length
        · simp only [if_pos hl]
        · have hn : h.ipc.th.val[q]? = none := List.getElem?_eq_none (Nat.le_of_not_lt hl)
          have hb := (hpast q (Nat.le_of_not_lt hl)).1
          simp only [if_neg hl, hn]
          by_cases hlt : q < tid.val + 1 <;> simp [hlt, tAbs, hb]
    · rw [hin q]; unfold grown
      have L : h.ipc.th.val.length = h.ipc.inbox.val.length := S.inbox
      by_cases hq : q = tid.val
      · simp [hq]
      · simp only [if_neg hq]
        by_cases hl : q < h.ipc.inbox.val.length
        · simp only [if_pos hl]
        · have hn : h.ipc.inbox.val[q]? = none := List.getElem?_eq_none (Nat.le_of_not_lt hl)
          have hb := (hpast q (by have := Nat.le_of_not_lt hl; rw [← L] at this; exact this)).2.2.1
          simp only [if_neg hl, hn]
          by_cases hlt : q < tid.val + 1 <;> simp [hlt, hb]
    · rw [hre q]; unfold grown
      have L : h.ipc.th.val.length = h.ipc.reply_to.val.length := S.reply
      by_cases hq : q = tid.val
      · simp [hq]
      · simp only [if_neg hq]
        by_cases hl : q < h.ipc.reply_to.val.length
        · simp only [if_pos hl]
        · have hn : h.ipc.reply_to.val[q]? = none := List.getElem?_eq_none (Nat.le_of_not_lt hl)
          have hb := (hpast q (by have := Nat.le_of_not_lt hl; rw [← L] at this; exact this)).2.2.2
          simp only [if_neg hl, hn]
          by_cases hlt : q < tid.val + 1 <;> simp [hlt, hb]
    · have hts' : tid.val < i2.space.val.length := by
        have := hts; rw [cast_u32_usize] at this; exact this
      simp only [alloc.vec.Vec.set, cast_u32_usize]
      rw [getElem?_set_nat _ _ _ _ hts']
      have L : h.ipc.th.val.length = h.ipc.space.val.length := S.space
      by_cases hq : q = tid.val
      · simp only [hq, if_true]; exact spaceAbs_of_lt hgl
      · simp only [if_neg hq]
        rw [hsp q]; unfold grown
        by_cases hl : q < h.ipc.space.val.length
        · simp only [if_pos hl]
        · have hn : h.ipc.space.val[q]? = none := List.getElem?_eq_none (Nat.le_of_not_lt hl)
          have hb := (hpast q (by have := Nat.le_of_not_lt hl; rw [← L] at this; exact this)).2.1
          simp only [if_neg hl, hn]
          by_cases hlt : q < tid.val + 1 <;> simp [hlt, hb]
  exact e ▸ Formal.Cap.Step.threadJoin _ _ _ hacts hfresh

#print axioms join_refines

end NonosExtraction.CapCoreView
