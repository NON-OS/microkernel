/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Growing and resetting the per-thread vectors**, on the extracted
`Ipc::reach` and `Ipc::reset` of `src/capabilities/core/ipc/types.rs`.
`reach_ok`: reaching thread `p` grows every per-thread vector to `p + 1`
entries with the defaults a new thread has (running, no table, nothing
delivered or owed, on no queue) and leaves the queues as they were.
`reset_ok`: after a reset, `p` itself runs with nothing delivered or owed,
and every other entry is what `reach` gives. `grown` names the vector a
grow leaves.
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


end NonosExtraction.CapCoreView
