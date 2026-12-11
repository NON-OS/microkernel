/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The mask write of `core::mask::narrow`.** `good_shape`: `Good` holds of
tables that differ from `Good` ones only in masks. `abs_setMask`: writing
`m` as row `pid` mask is `maskSetPost` on the abstraction.
-/

import NonosExtraction.CapCoreMaskShapeRefinement

open Aeneas Aeneas.Std Result NonosExtraction.CapCoreView Formal.Cap nonos_m_capabilities_core_step

set_option linter.unusedSimpArgs false

namespace NonosExtraction.CapCoreMask

theorem good_shape {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} {t u : Tables}
    (h : SameShape t u) (G : Good P kd t) : Good P kd u := by
  obtain ⟨⟨⟨hinv, haddr, hfree, hacyc⟩, hheld, hcover⟩, hrows, htabs, hcls⟩ := G
  refine ⟨⟨⟨?_, ?_, ?_, ?_⟩, ?_, ?_⟩, ?_, ?_, ?_⟩
  · intro p
    obtain ⟨l, hs, hn, hm⟩ := hinv p
    refine ⟨l, ?_, hn, fun y => by rw [parV_shape h]; exact hm y⟩
    rw [lnk_shape h]; exact sibs_shape h hs
  · intro y hy; rw [cell_shape h] at hy; rw [addrB_shape h]; exact haddr y hy
  · intro y hy; rw [parV_shape h] at hy; rw [lnk_shape h]; exact hfree y hy
  · intro y d; exact hacyc y (descV_shape (shape_symm h) d)
  · intro y z hp; rw [parV_shape h] at hp; rw [cell_shape h]; exact hheld y z hp
  · intro y hy; rw [okB_shape h] at hy; rw [addrB_shape h]; exact hcover y hy
  · intro U hU
    obtain ⟨p, hp⟩ := List.getElem?_of_mem hU
    rcases shape_row h p with ⟨T, U', ht, hu, _, hs, _⟩ | ⟨_, hu⟩
    · rw [hu] at hp; cases hp; rw [hs]; exact hrows T (List.mem_of_getElem? ht)
    · rw [hu] at hp; cases hp
  · show u.val.length ≤ 2 ^ 32; rw [length_shape h]; exact htabs
  · intro y k hk; rw [cell_shape h] at hk; exact hcls y k hk

theorem shape_setMask (t : Tables) (i : Std.Usize) (m : Std.U64) (hi : i.val < t.val.length) :
    SameShape t (Slice.set t i { t.val[i.val] with mask := m }) := by
  intro p
  rw [Slice.set_val_eq, List.getElem?_set]
  by_cases hp : i.val = p
  · subst hp; rw [if_pos rfl, if_pos hi, List.getElem?_eq_getElem hi]; rfl
  · rw [if_neg hp]

theorem liveN_shape {t u : Tables} (h : SameShape t u) (p : Nat) : liveN u p = liveN t p := by
  unfold liveN
  split
  · rcases shape_row h p with ⟨T, U, ht, hu, hl, _, _⟩ | ⟨ht, hu⟩
    · rw [ht, hu]; simp only [hl]
    · rw [ht, hu]
  · rfl

theorem cellN_shape {t u : Tables} (h : SameShape t u) (p q : Nat) : cellN u p q = cellN t p q := by
  unfold cellN; split
  · split
    · exact cell_shape h _
    · rfl
  · rfl

theorem abs_setMask (kd : Std.U8 → Formal.Cap.Kind) (b : St) (t : Tables) (c : Std.U64)
    (i : Std.Usize) (pid : Std.U32) (hi : i.val = pid.val) (m : Std.U64) (hil : i.val < t.val.length) :
    CapCoreView.abs kd b (Slice.set t i { t.val[i.val] with mask := m }) c =
      maskSetPost (CapCoreView.abs kd b t c) pid.val m.val := by
  have hs := shape_setMask t i m hil
  unfold CapCoreView.abs maskSetPost
  simp only
  congr 1
  funext q
  rw [liveN_shape hs]
  by_cases hq : q = pid.val
  · subst hq
    rw [if_pos rfl]
    split
    · have hm : maskN (Slice.set t i { t.val[i.val] with mask := m }) pid.val = m.val := by
        unfold maskN; rw [Slice.set_val_eq, ← hi, List.getElem?_set_self hil]
      simp only [Option.map_some, hm, cellN_shape hs]
    · rfl
  · rw [if_neg hq]
    split
    · have hm : maskN (Slice.set t i { t.val[i.val] with mask := m }) q = maskN t q := by
        unfold maskN; rw [Slice.set_val_eq, List.getElem?_set_ne (fun e => hq (by rw [← e, hi]))]
      simp only [hm, cellN_shape hs]
    · rfl

end NonosExtraction.CapCoreMask
