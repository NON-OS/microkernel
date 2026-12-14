/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Runs sorted by start**, for the search that places a run in the IOVA
holes and in the user DMA window. `SortedStart l`: a run never starts
above a run after it. `apart_sorted`: runs that are apart are sorted by
start. `take_below` and `drop_above`: what the search proves for each
index, read as the runs before the split and the runs from it on.
-/

import NonosExtraction.RunApartListRefinement
open Aeneas Aeneas.Std
namespace NonosExtraction.IovaHoles

/-- A run never starts above a run after it. -/
def SortedStart (l : List Run) : Prop :=
  ∀ (i j : Nat) (x y : Run), i ≤ j → l[i]? = some x → l[j]? = some y → x.1.val ≤ y.1.val

theorem apart_sorted (l : List Run) (h : Apart l) : SortedStart l := by
  intro i j x y hij hx hy
  rcases Nat.lt_or_eq_of_le hij with hlt | rfl
  · obtain ⟨hi, rfl⟩ := List.getElem?_eq_some_iff.1 hx
    obtain ⟨hj, rfl⟩ := List.getElem?_eq_some_iff.1 hy
    have := List.pairwise_iff_getElem.1 h.2 i j hi hj hlt
    have := h.1 _ (List.getElem_mem hi)
    omega
  · rw [hx] at hy; cases hy; exact le_refl _

theorem take_below (l : List Run) (k : Nat) (s : Nat)
    (h : ∀ j x, j < k → l[j]? = some x → x.1.val < s) : ∀ x ∈ l.take k, x.1.val < s := by
  intro x hx
  obtain ⟨j, hj, hjx⟩ := List.getElem_of_mem hx
  rw [List.getElem_take] at hjx
  simp only [List.length_take] at hj
  exact h j x (by omega) (by rw [List.getElem?_eq_getElem (by omega), hjx])

theorem drop_above (l : List Run) (k : Nat) (s : Nat)
    (h : ∀ j x, k ≤ j → l[j]? = some x → s ≤ x.1.val) : ∀ x ∈ l.drop k, s ≤ x.1.val := by
  intro x hx
  obtain ⟨j, hj, hjx⟩ := List.getElem_of_mem hx
  rw [List.getElem_drop] at hjx
  simp only [List.length_drop] at hj
  exact h (k + j) x (by omega) (by rw [List.getElem?_eq_getElem (by omega), hjx])

#print axioms apart_sorted
#print axioms take_below
#print axioms drop_above

end NonosExtraction.IovaHoles
