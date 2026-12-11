/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`links::rebuild`, on the extracted code of `src/capabilities/core/links.rs`:
it never fails and changes no capability (`rebuild_cells`). It writes the
index only.
-/

import NonosExtraction.CapCoreLinkOpsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- Same capabilities and as many tables. -/
def SameCells (t u : Tables) : Prop := (∀ x, cell u x = cell t x) ∧ u.length = t.length

theorem same_refl (t : Tables) : SameCells t t := ⟨fun _ => rfl, rfl⟩

theorem length_setLink (t : Tables) (s : SlotRef) (l : Link) :
    (setLink t s l).length = t.length := by
  unfold setLink; split
  · split <;> simp
  · rfl

theorem length_linkV (t : Tables) (x : SlotRef) : (linkV t x).length = t.length := by
  unfold linkV; split
  · rfl
  · split
    · simp only [length_setLink]; split <;> simp [length_setLink]
    · rfl

theorem same_linkV {t u : Tables} (h : SameCells t u) (x : SlotRef) : SameCells t (linkV u x) :=
  ⟨fun y => by rw [cell_linkV]; exact h.1 y, by rw [length_linkV]; exact h.2⟩

/-- A row rewritten with its liveness and slots kept. -/
theorem same_setRow {t u : Tables} (h : SameCells t u) (p : Std.Usize) (hp : p.val < u.length)
    (T : Table) (hl : T.live = (u.val[p.val]).live) (hs : T.slots = (u.val[p.val]).slots) :
    SameCells t (Slice.set u p T) := by
  refine ⟨fun x => ?_, by simp [h.2]⟩
  rw [← h.1 x]
  unfold cell
  by_cases hq : x.pid.val = p.val
  · rw [hq]
    simp only [Slice.set_val_eq, List.getElem?_set_self hp, List.getElem?_eq_getElem hp, hl, hs]
  · simp [Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hq)]

theorem clear_row_spec (t u : Tables) (p h : Std.Usize) (hu : SameCells t u) (hp : p.val < u.length) :
    capabilities.core.links.rebuild_loop0_loop0 u p h ⦃ r => SameCells t r ⦄ := by
  unfold capabilities.core.links.rebuild_loop0_loop0
  apply loop.spec_decr_nat
    (measure := fun (st : Tables × Std.Usize) => Usize.max + 1 - st.2.val)
    (inv := fun (st : Tables × Std.Usize) => SameCells t st.1 ∧ p.val < st.1.length)
  · rintro ⟨w, k⟩ ⟨hw, hpw⟩
    simp only at hw hpw
    dsimp only
    unfold capabilities.core.links.rebuild_loop0_loop0.body
    simp only [alloc.vec.Vec.index_mut_slice_index]
    step*
    · subst t1_post2
      refine ⟨same_setRow hw p hpw _ (by rw [t1_post1]) (by rw [t1_post1]), by simpa using hpw,
        by scalar_tac⟩
  · exact ⟨hu, hp⟩

theorem clear_spec (t u : Tables) (p : Std.Usize) (hu : SameCells t u) :
    capabilities.core.links.rebuild_loop0 u p ⦃ r => SameCells t r ⦄ := by
  unfold capabilities.core.links.rebuild_loop0
  apply loop.spec_decr_nat
    (measure := fun (st : Tables × Std.Usize) => Usize.max + 1 - st.2.val)
    (inv := fun (st : Tables × Std.Usize) => SameCells t st.1)
  · rintro ⟨w, k⟩ hw
    simp only at hw
    dsimp only
    unfold capabilities.core.links.rebuild_loop0.body
    step*
    · step with clear_row_spec t w k 0#usize hw (by scalar_tac)
      step*
  · exact hu

theorem relink_row_spec (t u : Tables) (p h : Std.Usize) (hu : SameCells t u)
    (hp : p.val < u.length) :
    capabilities.core.links.rebuild_loop1_loop0 u p h ⦃ r => SameCells t r ⦄ := by
  unfold capabilities.core.links.rebuild_loop1_loop0
  apply loop.spec_decr_nat
    (measure := fun (st : Tables × Std.Usize) => Usize.max + 1 - st.2.val)
    (inv := fun (st : Tables × Std.Usize) => SameCells t st.1 ∧ p.val < st.1.length)
  · rintro ⟨w, k⟩ ⟨hw, hpw⟩
    simp only at hw hpw
    dsimp only
    unfold capabilities.core.links.rebuild_loop1_loop0.body
    simp only [alloc.vec.Vec.index_slice_index, lift, bind_tc_ok]
    step*
    split
    · simp only [link_eq, bind_tc_ok]
      step*
      exact ⟨same_linkV hw _, by rw [length_linkV]; exact hpw, by scalar_tac⟩
    · step*
  · exact ⟨hu, hp⟩

theorem relink_spec (t u : Tables) (p : Std.Usize) (hu : SameCells t u) :
    capabilities.core.links.rebuild_loop1 u p ⦃ r => SameCells t r ⦄ := by
  unfold capabilities.core.links.rebuild_loop1
  apply loop.spec_decr_nat
    (measure := fun (st : Tables × Std.Usize) => Usize.max + 1 - st.2.val)
    (inv := fun (st : Tables × Std.Usize) => SameCells t st.1)
  · rintro ⟨w, k⟩ hw
    simp only at hw
    dsimp only
    unfold capabilities.core.links.rebuild_loop1.body
    step*
    step with relink_row_spec t w k 0#usize hw (by scalar_tac)
    step*
  · exact hu

/-- **`rebuild` changes no capability,** and never fails. -/
theorem rebuild_cells (t : Tables) :
    capabilities.core.links.rebuild t ⦃ r => ∀ x, cell r x = cell t x ⦄ := by
  unfold capabilities.core.links.rebuild
  step with clear_spec t t 0#usize (same_refl t)
  apply WP.spec_mono (relink_spec t _ 0#usize (by assumption))
  exact fun r h => h.1

end NonosExtraction.CapCoreView
