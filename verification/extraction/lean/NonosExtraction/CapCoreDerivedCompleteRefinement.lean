/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`revoke::derived` answers yes for every derivation (`derived_complete`), on
the extracted code of `src/capabilities/core/revoke.rs`, when no capability is
derived from itself and its bound is at least the number of slots: each step
up the chain reaches a slot not seen before, so the chain is shorter than
the bound.
-/

import NonosExtraction.CapCoreDescSetRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

attribute [local instance] Classical.propDecidable

/-- The positions strictly between `x` and `a` on `x` chain. -/
noncomputable def Anc (t0 u : Tables) (a x : SlotRef) : Finset (Nat × Nat) :=
  (Pos t0).filter (fun q => ∃ y, key y = q ∧ DescV u x y ∧ DescV u y a)

/-- The positions of `a` derivations. -/
noncomputable def Dset (t0 u : Tables) (a : SlotRef) : Finset (Nat × Nat) :=
  (Pos t0).filter (fun q => ∃ y, key y = q ∧ DescV u y a)

theorem anc_step {t0 u : Tables} {a x y : SlotRef} (hacyc : ∀ y, ¬ DescV u y y)
    (hp : parV u x = some y) (hy : DescV u y a) (hc : ∀ z, cell u z ≠ none → cell t0 z ≠ none) :
    (Anc t0 u a y).card < (Anc t0 u a x).card := by
  apply Finset.card_lt_card
  rw [Finset.ssubset_iff_of_subset]
  · refine ⟨key y, ?_, ?_⟩
    · exact Finset.mem_filter.2 ⟨key_mem_pos (hc _ (descV_occupied hy)), y, rfl, DescV.child hp, hy⟩
    · intro hm
      obtain ⟨-, w, hw, hyw, -⟩ := Finset.mem_filter.1 hm
      rw [key_inj hw] at hyw
      exact hacyc _ hyw
  · intro q hq
    obtain ⟨hq, w, hw, hyw, hwa⟩ := Finset.mem_filter.1 hq
    exact Finset.mem_filter.2 ⟨hq, w, hw, descV_trans (DescV.child hp) hyw, hwa⟩

theorem anc_lt {t0 u : Tables} {a x : SlotRef} (hacyc : ∀ y, ¬ DescV u y y) (hx : DescV u x a)
    (hc : ∀ z, cell u z ≠ none → cell t0 z ≠ none) : (Anc t0 u a x).card < total t0 := by
  have h1 : (Anc t0 u a x).card < (Dset t0 u a).card := by
    apply Finset.card_lt_card
    rw [Finset.ssubset_iff_of_subset]
    · refine ⟨key x, Finset.mem_filter.2 ⟨key_mem_pos (hc _ (descV_occupied hx)), x, rfl, hx⟩, ?_⟩
      intro hm
      obtain ⟨-, w, hw, hxw, -⟩ := Finset.mem_filter.1 hm
      rw [key_inj hw] at hxw
      exact hacyc _ hxw
    · intro q hq
      obtain ⟨hq, w, hw, -, hwa⟩ := Finset.mem_filter.1 hq
      exact Finset.mem_filter.2 ⟨hq, w, hw, hwa⟩
  have h2 : (Dset t0 u a).card ≤ (Pos t0).card := Finset.card_filter_le _ _
  have h3 := card_pos t0
  omega

/-- **`derived` finds every derivation.** -/
theorem derived_complete (t0 u : Tables) (x a : SlotRef) (bound : Std.Usize)
    (hacyc : ∀ y, ¬ DescV u y y) (hc : ∀ z, cell u z ≠ none → cell t0 z ≠ none)
    (hx : DescV u x a) (hb : total t0 ≤ bound.val) :
    capabilities.core.revoke.derived u x a bound ⦃ r => r = true ⦄ := by
  unfold capabilities.core.revoke.derived capabilities.core.revoke.derived_loop
  apply loop.spec_decr_nat
    (measure := fun (st : SlotRef × Std.Usize × Bool × Bool) => st.2.1.val)
    (inv := fun (st : SlotRef × Std.Usize × Bool × Bool) =>
      st.2.2.1 = st.2.2.2 ∧
      (st.2.2.1 = false → DescV u st.1 a ∧ (Anc t0 u a st.1).card < st.2.1.val))
  · rintro ⟨c, l, f, s⟩ ⟨hfs, hf⟩
    simp only at hfs hf
    dsimp only
    unfold capabilities.core.revoke.derived_loop.body
    cases s <;> cases f <;> simp at hfs
    · obtain ⟨hca, hlt⟩ := hf rfl
      have hl0 : l > 0#usize := by scalar_tac
      simp only [Bool.false_eq_true, if_false, if_pos hl0, parent_spec, bind_tc_ok]
      rcases descV_first hca with hp | ⟨z, hp, hz⟩
      · simp only [hp, slotref_eq, decide_true, if_true, bind_tc_ok]
        step*
      · simp only [hp, slotref_eq, bind_tc_ok]
        by_cases hza : z = a
        · subst hza; simp only [decide_true, if_true, bind_tc_ok]; step*
        · simp only [hza, decide_false, Bool.false_eq_true, if_false, bind_tc_ok]
          have := anc_step hacyc hp hz hc
          step*
    · simp
  · refine ⟨rfl, fun _ => ⟨hx, ?_⟩⟩
    simp only
    have := anc_lt hacyc hx hc
    omega

end NonosExtraction.CapCoreView
