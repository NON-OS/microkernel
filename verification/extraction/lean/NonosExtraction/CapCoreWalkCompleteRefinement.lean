/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The walk of Revoke, on the extracted code of `src/capabilities/core/revoke.rs`,
over a well-formed index (`IdxOk`): it answers true, and it ends with nothing
derived from `a` (`walk_loop_complete`). Each step goes down to a child, or
empties a leaf and goes up; `Phi` falls with every step, so the fuel never
runs out.
-/

import NonosExtraction.CapCoreWalkMeasureRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

attribute [local instance] Classical.propDecidable

/-- Every capability still held that was derived from `a` is still derived
    from it: the walk never cuts a chain above a slot it keeps. -/
def Down (t u : Tables) (a : SlotRef) : Prop :=
  ∀ y, cell u y ≠ none → DescV t y a → DescV u y a

theorem cell_putV_none {u : Tables} {x : SlotRef} (hc : cell u x ≠ none) (y : SlotRef) :
    cell (putV u x none) y = if y = x then none else cell u y := by
  rw [cell_putV]; by_cases hy : y = x <;> simp [hy, okB_of_cell hc]

theorem walk_loop_complete (t : Tables) (a : SlotRef) (slots fuel : Std.Usize)
    (hs : total t ≤ slots.val) (u : Tables) (cur : SlotRef) (O : IdxOk u)
    (hcl : Cleared t u a) (hd : Down t u a) (hcur : cur = a ∨ DescV u cur a)
    (hf : Phi t u a cur + 1 ≤ fuel.val) :
    capabilities.core.revoke.walk_loop u a slots fuel cur true false ⦃ r =>
      r.1 = true ∧ IdxOk r.2 ∧ Cleared t r.2 a ∧ Down t r.2 a ∧ ∀ y, ¬ DescV r.2 y a ⦄ := by
  unfold capabilities.core.revoke.walk_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Tables × Std.Usize × SlotRef × Bool × Bool) =>
      st.2.1.val + (if st.2.2.2.2 then 0 else 1))
    (inv := fun (st : Tables × Std.Usize × SlotRef × Bool × Bool) =>
      st.2.2.2.1 = true ∧ IdxOk st.1 ∧ Cleared t st.1 a ∧ Down t st.1 a ∧
      (st.2.2.2.2 = true → ∀ y, ¬ DescV st.1 y a) ∧
      (st.2.2.2.2 = false → (st.2.2.1 = a ∨ DescV st.1 st.2.2.1 a) ∧
        Phi t st.1 a st.2.2.1 + 1 ≤ st.2.1.val))
  · rintro ⟨w, f, c, o, d⟩ ⟨ho, Ow, hclw, hdw, hdone, hrun⟩
    simp only at ho hclw hdw hdone hrun
    dsimp only
    unfold capabilities.core.revoke.walk_loop.body
    have hc : ∀ z, cell w z ≠ none → cell t z ≠ none := fun z hz => by
      rcases hclw z with e | ⟨e, -⟩
      · rwa [← e]
      · exact absurd e hz
    cases d
    · obtain ⟨hca, hphi⟩ := hrun rfl
      simp only [Bool.false_eq_true, if_false]
      change IdxOk w at Ow
      have hf0 : ¬ f = 0#usize := fun e => by rw [e] at hphi; simp at hphi
      simp only [hf0, if_false, at_spec, bind_tc_ok]
      step
      rcases hfirst : (lnk w c).first with _ | child
      · simp only [slotref_eq, bind_tc_ok]
        by_cases hcaa : c = a
        · simp only [hcaa, decide_true, if_true]
          simp only [WP.spec_ok]
          refine ⟨ho, Ow, hclw, hdw, fun _ y hy => ?_, (fun h => by cases h), by simp; omega⟩
          obtain ⟨c', hc'⟩ := descV_has_child hy
          exact first_none_leaf Ow.inv (hcaa ▸ hfirst) c' hc'
        · simp only [hcaa, decide_false, Bool.false_eq_true, if_false]
          have hcd : DescV w c a := hca.resolve_left hcaa
          step with derived_complete t w c a slots Ow.acyc hc hcd hs
          simp only [*, if_true, parent_spec, bind_tc_ok]
          obtain ⟨p, hp, hpa⟩ : ∃ p, parV w c = some p ∧ (p = a ∨ DescV w p a) := by
            rcases descV_first hcd with h | ⟨z, h, hz⟩
            · exact ⟨a, h, Or.inl rfl⟩
            · exact ⟨z, h, Or.inr hz⟩
          rw [hp]
          simp only [put_spec, bind_tc_ok, WP.spec_ok]
          have hcc := cell_of_parV hp
          have hleaf : ∀ c', parV w c' ≠ some c := first_none_leaf Ow.inv hfirst
          have hu : ∀ y, y ≠ c → parV (putV w c none) y = parV w y := fun y hy => by
            rw [parV_putV_none hcc, if_neg hy]
          have hpx' : parV (putV w c none) c = none := by rw [parV_putV_none hcc, if_pos rfl]
          have hpc : p ≠ c := fun e => Ow.acyc c (DescV.child (e ▸ hp))
          have := phi_up (t0 := t) Ow.acyc hleaf hcd hp hpx' hu hc
          refine ⟨trivial, idxOk_put_leaf Ow hp hfirst, cleared_put hclw hcd, ?_, (fun h => by cases h),
            fun _ => ⟨?_, by scalar_tac⟩, by simp; omega⟩
          · intro y hy hty
            rw [cell_putV_none hcc] at hy
            split at hy
            · exact absurd rfl hy
            · rename_i hyc
              exact descV_clear_leaf hleaf hu hyc (hdw y hy hty)
          · rcases hpa with e | h
            · exact Or.inl e
            · exact Or.inr (descV_clear_leaf hleaf hu hpc h)
      · simp only [WP.spec_ok]
        have hp := first_child Ow.inv hfirst
        have := phi_down (t0 := t) Ow.acyc hca hp hc
        refine ⟨ho, Ow, hclw, hdw, (fun h => by cases h), fun _ => ⟨Or.inr ?_, by scalar_tac⟩,
          by simp; omega⟩
        rcases hca with rfl | h
        · exact DescV.child hp
        · exact descV_trans (DescV.child hp) h
    · simp only [if_true]
      exact ⟨ho, Ow, hclw, hdw, hdone rfl⟩
  · exact ⟨rfl, O, hcl, hd, (fun h => by cases h), fun _ => ⟨hcur, hf⟩⟩

/-- **Revoke walk is complete, and its fuel is enough.** Over a well-formed
    index, with twice the slots plus two fitting in a `usize`, the walk
    answers true (so revoke never reaches `IndexBroken`), keeps the index
    well-formed, and empties exactly the slots derived from `a`. -/
theorem walk_complete (t : Tables) (a : SlotRef) (O : IdxOk t) (h : 2 * total t + 2 ≤ Usize.max) :
    capabilities.core.revoke.walk t a ⦃ r =>
      r.1 = true ∧ IdxOk r.2 ∧ ∀ y, cell r.2 y = if DescV t y a then none else cell t y ⦄ := by
  apply walk_fuel t a h
  intro slots fuel hs hf
  have hphi := phi_le t t a a
  apply WP.spec_mono (walk_loop_complete t a slots fuel (by omega) t a O (cleared_refl t a)
    (fun _ _ h => h) (Or.inl rfl) (by omega))
  rintro ⟨ok, u⟩ ⟨hok, Ou, hcl, hd, hno⟩
  refine ⟨hok, Ou, fun y => ?_⟩
  simp only
  split
  · rename_i hy
    rcases hcl y with e | ⟨e, -⟩
    · by_contra hne
      exact hno y (hd y hne hy)
    · exact e
  · rename_i hy
    rcases hcl y with e | ⟨-, hd'⟩
    · exact e
    · exact absurd hd' hy

end NonosExtraction.CapCoreView
