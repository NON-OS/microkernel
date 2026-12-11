/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Why revoke walk ends within its fuel. `Phi` counts the positions of `a`
derivations, plus those of them not on the current chain of the walk. Going down
to a child (`phi_down`) or emptying a leaf and going up to its parent
(`phi_up`) each lowers it by at least one, and it starts at no more than
twice the number of slots (`phi_le`).
-/

import NonosExtraction.CapCoreDerivedCompleteRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

attribute [local instance] Classical.propDecidable

/-- `a` derivations off the chain from `cur`. -/
noncomputable def Off (t0 u : Tables) (a cur : SlotRef) : Finset (Nat × Nat) :=
  (Pos t0).filter (fun q => ∃ y, key y = q ∧ DescV u y a ∧ ¬ (y = cur ∨ DescV u cur y))

noncomputable def Phi (t0 u : Tables) (a cur : SlotRef) : Nat :=
  (Dset t0 u a).card + (Off t0 u a cur).card

theorem phi_le (t0 u : Tables) (a cur : SlotRef) : Phi t0 u a cur ≤ 2 * total t0 := by
  have h1 : (Dset t0 u a).card ≤ (Pos t0).card := Finset.card_filter_le _ _
  have h2 : (Off t0 u a cur).card ≤ (Pos t0).card := Finset.card_filter_le _ _
  have := card_pos t0
  unfold Phi; omega

theorem phi_down {t0 u : Tables} {a cur c : SlotRef} (hacyc : ∀ y, ¬ DescV u y y)
    (hcur : cur = a ∨ DescV u cur a) (hp : parV u c = some cur)
    (hc : ∀ z, cell u z ≠ none → cell t0 z ≠ none) :
    Phi t0 u a c < Phi t0 u a cur := by
  have hca : DescV u c a := by
    rcases hcur with rfl | h
    · exact DescV.child hp
    · exact descV_trans (DescV.child hp) h
  have : (Off t0 u a c).card < (Off t0 u a cur).card := by
    apply Finset.card_lt_card
    rw [Finset.ssubset_iff_of_subset]
    · refine ⟨key c, Finset.mem_filter.2 ⟨key_mem_pos (hc _ (descV_occupied hca)), c, rfl, hca, ?_⟩, ?_⟩
      · rintro (e | h)
        · exact hacyc c (by rw [← e] at hp; exact DescV.child hp)
        · exact hacyc c (descV_trans (DescV.child hp) h)
      · intro hm
        obtain ⟨-, w, hw, -, hn⟩ := Finset.mem_filter.1 hm
        exact hn (Or.inl (key_inj hw))
    · intro q hq
      obtain ⟨hq, w, hw, hwa, hn⟩ := Finset.mem_filter.1 hq
      refine Finset.mem_filter.2 ⟨hq, w, hw, hwa, ?_⟩
      rintro (e | h)
      · exact hn (Or.inr (by rw [e]; exact DescV.child hp))
      · exact hn (Or.inr (descV_trans (DescV.child hp) h))
  unfold Phi; omega

theorem descV_mono {u u' : Tables} (hpar : ∀ y z, parV u' y = some z → parV u y = some z)
    {y a : SlotRef} (h : DescV u' y a) : DescV u y a := by
  induction h with
  | child hp => exact DescV.child (hpar _ _ hp)
  | up _ hp ih => exact DescV.up ih (hpar _ _ hp)

theorem phi_up {t0 u u' : Tables} {a x p : SlotRef} (hacyc : ∀ y, ¬ DescV u y y)
    (hleaf : ∀ c, parV u c ≠ some x) (hxa : DescV u x a) (hp : parV u x = some p)
    (hpx' : parV u' x = none) (hu : ∀ y, y ≠ x → parV u' y = parV u y)
    (hc : ∀ z, cell u z ≠ none → cell t0 z ≠ none) :
    Phi t0 u' a p < Phi t0 u a x := by
  have hpar : ∀ y z, parV u' y = some z → parV u y = some z := by
    intro y z h
    by_cases hy : y = x
    · rw [hy, hpx'] at h; cases h
    · rwa [← hu y hy]
  have hnx : ∀ b, ¬ DescV u' x b := fun b h => by
    rcases descV_first h with h | ⟨z, h, -⟩ <;> rw [hpx'] at h <;> cases h
  have hD : (Dset t0 u' a).card < (Dset t0 u a).card := by
    apply Finset.card_lt_card
    rw [Finset.ssubset_iff_of_subset]
    · refine ⟨key x, Finset.mem_filter.2 ⟨key_mem_pos (hc _ (descV_occupied hxa)), x, rfl, hxa⟩, ?_⟩
      intro hm
      obtain ⟨-, w, hw, hwa⟩ := Finset.mem_filter.1 hm
      rw [key_inj hw] at hwa; exact hnx a hwa
    · intro q hq
      obtain ⟨hq, w, hw, hwa⟩ := Finset.mem_filter.1 hq
      exact Finset.mem_filter.2 ⟨hq, w, hw, descV_mono hpar hwa⟩
  have hpx : p ≠ x := fun e => hacyc x (DescV.child (e ▸ hp))
  have hO : Off t0 u' a p ⊆ Off t0 u a x := by
    intro q hq
    obtain ⟨hq, w, hw, hwa, hn⟩ := Finset.mem_filter.1 hq
    refine Finset.mem_filter.2 ⟨hq, w, hw, descV_mono hpar hwa, ?_⟩
    rintro (e | h)
    · rw [e] at hwa; exact hnx a hwa
    · rcases descV_first h with h1 | ⟨z, h1, h2⟩
      · rw [hp] at h1; exact hn (Or.inl (Option.some.inj h1).symm)
      · rw [hp] at h1; cases h1
        exact hn (Or.inr (descV_clear_leaf hleaf hu hpx h2))
  have := Finset.card_le_card hO
  unfold Phi; omega

end NonosExtraction.CapCoreView
