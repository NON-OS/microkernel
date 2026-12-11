/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`slot::put`, the one writer of a capability slot, on the extracted code of
`src/capabilities/core/slot.rs`. It never fails, and it changes the
capability at `s` to `v` where `s` is a valid handle, and no other
capability (`cell_putV`).
-/

import NonosExtraction.CapCoreLinkOpsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The tables with slot `s` set to `v`, where table `s.pid` exists. -/
noncomputable def setSlot (t : Tables) (s : SlotRef) (v : Option Cap) : Tables :=
  match t.val[s.pid.val]? with
  | some T =>
      Slice.set t (UScalar.cast .Usize s.pid) { T with slots := T.slots.set (UScalar.cast .Usize s.handle) v }
  | none => t

theorem cell_setSlot (t : Tables) (s : SlotRef) (v : Option Cap) (x : SlotRef)
    (hs : okB t s.pid s.handle = true) :
    cell (setSlot t s v) x = if x = s then v else cell t x := by
  unfold setSlot
  cases e : t.val[s.pid.val]? with
  | none => simp [okB, e] at hs
  | some T =>
    have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
    have hv : T.live = true ∧ s.handle.val ≠ 0 ∧ s.handle.val < T.slots.length := by
      simpa [okB, e, and_assoc] using hs
    simp only
    unfold cell
    by_cases hq : x.pid = s.pid
    · have hqv : x.pid.val = s.pid.val := by rw [hq]
      rw [hqv]
      simp only [Slice.set_val_eq, cast_u32_usize, List.getElem?_set_self hl, hv.1, true_and]
      by_cases hh : x.handle = s.handle
      · have hx : x = s := by cases x; cases s; simp_all
        subst hx
        simp [hv.2.1, alloc.vec.Vec.set_val_eq, hv.2.2]
      · have hhv : x.handle.val ≠ s.handle.val := fun h => hh (UScalar.eq_of_val_eq h)
        have hx : x ≠ s := fun h => hh (h ▸ rfl)
        simp [hx, e, hv.1, alloc.vec.Vec.set_val_eq, List.getElem?_set_ne (Ne.symm hhv)]
    · have hqv : x.pid.val ≠ s.pid.val := fun h => hq (UScalar.eq_of_val_eq h)
      have hx : x ≠ s := fun h => hq (h ▸ rfl)
      simp [hx, Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hqv)]

theorem okB_setLink (t : Tables) (s : SlotRef) (l : Link) (p h : Std.U32) :
    okB (setLink t s l) p h = okB t p h := by
  unfold setLink
  cases e : t.val[s.pid.val]? with
  | none => rfl
  | some T =>
    simp only
    split
    · have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
      unfold okB
      by_cases hq : p.val = s.pid.val
      · rw [hq, e]; simp [Slice.set_val_eq, List.getElem?_set_self hl]
      · simp [Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hq)]
    · rfl

theorem okB_unlinkV (t : Tables) (x : SlotRef) (p h : Std.U32) :
    okB (unlinkV t x) p h = okB t p h := by
  unfold unlinkV
  simp only [okB_setLink]
  split <;> split <;> (try split) <;> (try split) <;> simp [okB_setLink]

/-- `put` on the views: the index entry of the old capability out, the slot
    written, the entry of the new one in. -/
noncomputable def putV (t : Tables) (s : SlotRef) (v : Option Cap) : Tables :=
  if okB t s.pid s.handle then
    let t1 := if (cell t s).isSome then unlinkV t s else t
    let t2 := setSlot t1 s v
    if v.isSome then linkV t2 s else t2
  else t

/-- **`put` writes exactly one capability.** -/
theorem cell_putV (t : Tables) (s : SlotRef) (v : Option Cap) (x : SlotRef) :
    cell (putV t s v) x = if okB t s.pid s.handle = true ∧ x = s then v else cell t x := by
  unfold putV
  by_cases hs : okB t s.pid s.handle = true
  · have h1 : okB (if (cell t s).isSome then unlinkV t s else t) s.pid s.handle = true := by
      split <;> simp_all [okB_unlinkV]
    simp only [hs, if_true, true_and]
    have hc : cell (if (cell t s).isSome then unlinkV t s else t) x = cell t x := by
      split <;> simp [cell_unlinkV]
    split <;> simp [cell_linkV, cell_setSlot _ _ _ _ h1, hc]
  · simp [hs]

theorem write_post (u : Tables) (s : SlotRef) (v : Option Cap) (hk : okB u s.pid s.handle = true) :
    (do
      let (t1, index_mut_back) ← u.index_mut_usize (UScalar.cast UScalarTy.Usize s.pid)
      let (_, index_mut_back1) ← t1.slots.index_mut_usize (UScalar.cast UScalarTy.Usize s.handle)
      if v.isSome = true then
          capabilities.core.links.link
            (index_mut_back { live := t1.live, mask := t1.mask, slots := index_mut_back1 v, links := t1.links }) s
        else
          ok (index_mut_back { live := t1.live, mask := t1.mask, slots := index_mut_back1 v, links := t1.links })) ⦃
    r => r = if v.isSome = true then linkV (setSlot u s v) s else setSlot u s v ⦄ := by
  cases eu : u.val[s.pid.val]? with
  | none => simp [okB, eu] at hk
  | some U =>
  have hul : s.pid.val < u.length := (List.getElem?_eq_some_iff.mp eu).1
  have hU : u.val[s.pid.val] = U := (List.getElem?_eq_some_iff.mp eu).2
  have hh : s.handle.val < U.slots.length := by
    have := hk; simp [okB, eu] at this; exact this.2.2
  have hw : setSlot u s v = Slice.set u (UScalar.cast .Usize s.pid)
      { U with slots := U.slots.set (UScalar.cast .Usize s.handle) v } := by
    simp [setSlot, eu]
  rw [hw]
  step*
  all_goals
    have ht : t1 = U := by rw [t1_post1, ← hU]; simp only [cast_u32_usize]
    subst ht t1_post2 __post2
    simp [link_eq]

theorem put_post (t : Tables) (s : SlotRef) (v : Option Cap) :
    capabilities.core.slot.put t s v ⦃ r => r = putV t s v ⦄ := by
  unfold capabilities.core.slot.put putV
  rw [handle_ok_spec]; simp only [bind_tc_ok]
  by_cases hs : okB t s.pid s.handle = true
  · cases e : t.val[s.pid.val]? with
    | none => simp [okB, e] at hs
    | some T =>
    have hl : s.pid.val < t.length := (List.getElem?_eq_some_iff.mp e).1
    have hT : t.val[s.pid.val] = T := (List.getElem?_eq_some_iff.mp e).2
    have hv : T.live = true ∧ s.handle.val ≠ 0 ∧ s.handle.val < T.slots.length := by
      simpa [okB, e, and_assoc] using hs
    have hc : T.slots.val[s.handle.val]'hv.2.2 = cell t s := by
      simp [cell, e, hv.1, hv.2.1, hv.2.2]
    simp only [hs, if_true, lift, bind_tc_ok, alloc.vec.Vec.index_slice_index,
      alloc.vec.Vec.index_mut_slice_index]
    step
    step
    subst t_post
    have ho : o = cell t s := by rw [o_post, ← hc]; simp only [cast_u32_usize, hT]
    subst ho
    by_cases hcs : (cell t s).isSome = true
    · simp only [hcs, if_true, unlink_eq, bind_tc_ok]
      exact write_post _ s v (by simp [okB_unlinkV, hs])
    · simp only [hcs, if_false, bind_tc_ok, Bool.false_eq_true]
      exact write_post _ s v hs
  · simp [hs]

theorem put_spec (t : Tables) (s : SlotRef) (v : Option Cap) :
    capabilities.core.slot.put t s v = ok (putV t s v) := by
  obtain ⟨r, hr, he⟩ := WP.spec_imp_exists (put_post t s v)
  rw [hr, he]

end NonosExtraction.CapCoreView
