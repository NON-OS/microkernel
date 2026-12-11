/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The one writer of the derivation index, `links::put_link`, on the extracted
code of `src/capabilities/core/links.rs`. It never fails, and it returns
`setLink`: the entry at `s` replaced where `s` is addressable, every table
otherwise as it was. So it changes no capability (`cell_setLink`) and no
other index entry (`lnk_setLink`).
-/

import NonosExtraction.CapCoreViewRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The tables with the index entry at `s` set to `l`, where `s` has one. -/
noncomputable def setLink (t : Tables) (s : SlotRef) (l : Link) : Tables :=
  match t.val[s.pid.val]? with
  | some T => if addrB t s then
      Slice.set t (UScalar.cast .Usize s.pid) { T with links := T.links.set (UScalar.cast .Usize s.handle) l }
    else t
  | none => t

theorem put_link_post (t : Tables) (s : SlotRef) (l : Link) :
    capabilities.core.links.put_link t s l ⦃ r => r = setLink t s l ⦄ := by
  unfold capabilities.core.links.put_link setLink
  rw [addressable_spec]; simp only [bind_tc_ok]
  cases e : t.val[s.pid.val]? with
  | none => simp [addrB, e]
  | some T =>
    have hl : s.pid.val < t.length := (List.getElem?_eq_some_iff.mp e).1
    have hT : t.val[s.pid.val] = T := (List.getElem?_eq_some_iff.mp e).2
    simp only
    by_cases ha : addrB t s = true
    · have hh : s.handle.val < T.links.length := by
        simp only [addrB, e, Bool.and_eq_true, decide_eq_true_eq] at ha; exact ha.2
      simp only [ha, if_true, lift, bind_tc_ok, alloc.vec.Vec.index_mut_slice_index]
      step*
      subst_vars
      simp_all
    · simp [ha]

theorem put_link_spec (t : Tables) (s : SlotRef) (l : Link) :
    capabilities.core.links.put_link t s l = ok (setLink t s l) := by
  obtain ⟨r, hr, he⟩ := WP.spec_imp_exists (put_link_post t s l)
  rw [hr, he]

/-- **The index writer changes no capability.** -/
theorem cell_setLink (t : Tables) (s : SlotRef) (l : Link) (x : SlotRef) :
    cell (setLink t s l) x = cell t x := by
  unfold setLink
  cases e : t.val[s.pid.val]? with
  | none => rfl
  | some T =>
    simp only
    split
    · have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
      unfold cell
      by_cases hq : x.pid.val = s.pid.val
      · rw [hq, e]
        simp only [Slice.set_val_eq, cast_u32_usize, List.getElem?_set_self hl]
      · simp [Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hq)]
    · rfl

/-- **It changes exactly the entry at `s`, where `s` has one.** -/
theorem lnk_setLink (t : Tables) (s : SlotRef) (l : Link) (x : SlotRef) :
    lnk (setLink t s l) x = if addrB t s = true ∧ x.pid = s.pid ∧ x.handle = s.handle then l
      else lnk t x := by
  unfold setLink
  cases e : t.val[s.pid.val]? with
  | none =>
    have : addrB t s = false := by simp [addrB, e]
    simp [this]
  | some T =>
    simp only
    by_cases ha : addrB t s = true
    · have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
      have hlv : T.live = true ∧ s.handle.val < T.links.length := by
        simpa [addrB, e] using ha
      rw [if_pos ha]
      unfold lnk
      by_cases hq : x.pid = s.pid
      · have hqv : x.pid.val = s.pid.val := by rw [hq]
        rw [hqv]
        simp only [Slice.set_val_eq, cast_u32_usize, List.getElem?_set_self hl, hlv.1, if_true]
        by_cases hh : x.handle = s.handle
        · have hhv : x.handle.val = s.handle.val := by rw [hh]
          simp [hq, hh, ha, alloc.vec.Vec.set_val_eq, hlv.2]
        · have hhv : x.handle.val ≠ s.handle.val := fun h => hh (UScalar.eq_of_val_eq h)
          simp [hq, hh, ha, e, hlv.1, alloc.vec.Vec.set_val_eq, List.getElem?_set_ne (Ne.symm hhv)]
      · have hqv : x.pid.val ≠ s.pid.val := fun h => hq (UScalar.eq_of_val_eq h)
        simp [hq, Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hqv)]
    · simp [ha]

end NonosExtraction.CapCoreView
