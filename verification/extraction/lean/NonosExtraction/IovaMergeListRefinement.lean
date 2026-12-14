/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Inserting a range and merging it with touching neighbours frees exactly
that range**: the list facts behind the merge path of `give_back` in
`src/hardware/broker/confine/iova_holes.rs` and `VaWindow::release` in
`src/hardware/broker/va_window.rs`. `cov_insertIdx`: a run inserted at
any index adds exactly its own addresses. `merge_spec`: two neighbours,
the first ending where the second starts, made one range, free the same
addresses, and every range still starts at or below its end.
-/

import NonosExtraction.IovaGiveBackLoopRefinement
open Aeneas Aeneas.Std
namespace NonosExtraction.IovaHoles

theorem cov_append (l m : List (Std.U64 × Std.U64)) (a : Nat) :
    Cov (l ++ m) a ↔ Cov l a ∨ Cov m a := by
  simp only [Cov, List.mem_append]
  constructor
  · rintro ⟨h, hm | hm, hh⟩
    · exact Or.inl ⟨h, hm, hh⟩
    · exact Or.inr ⟨h, hm, hh⟩
  · rintro (⟨h, hm, hh⟩ | ⟨h, hm, hh⟩)
    · exact ⟨h, Or.inl hm, hh⟩
    · exact ⟨h, Or.inr hm, hh⟩

theorem cov_cons (x : Std.U64 × Std.U64) (l : List (Std.U64 × Std.U64)) (a : Nat) :
    Cov (x :: l) a ↔ (x.1.val ≤ a ∧ a < x.2.val) ∨ Cov l a := by
  have := cov_append [x] l a
  simp only [List.singleton_append] at this
  rw [this]; simp [Cov]

theorem cov_insertIdx (l : List (Std.U64 × Std.U64)) (i : Nat) (x : Std.U64 × Std.U64) (hi : i ≤ l.length) (a : Nat) :
    Cov (l.insertIdx i x) a ↔ Cov l a ∨ (x.1.val ≤ a ∧ a < x.2.val) := by
  simp only [Cov, List.mem_insertIdx hi]
  constructor
  · rintro ⟨h, rfl | hm, hh⟩
    · exact Or.inr hh
    · exact Or.inl ⟨h, hm, hh⟩
  · rintro (⟨h, hm, hh⟩ | hh)
    · exact ⟨h, Or.inr hm, hh⟩
    · exact ⟨x, Or.inl rfl, hh⟩

theorem wf_insertIdx (l : List (Std.U64 × Std.U64)) (i : Nat) (x : Std.U64 × Std.U64) (hi : i ≤ l.length)
    (hwf : Wf l) (hx : x.1.val ≤ x.2.val) : Wf (l.insertIdx i x) := by
  intro h hm
  rcases (List.mem_insertIdx hi).1 hm with rfl | hm
  · exact hx
  · exact hwf h hm

/-- Two neighbours, the first ending where the second starts, made one. -/
theorem merge_split (M : List (Std.U64 × Std.U64)) (j : Nat) (hj : j + 1 < M.length) :
    (M.eraseIdx (j + 1)).set j (M[j].1, M[j + 1].2) =
      M.take j ++ (M[j].1, M[j + 1].2) :: M.drop (j + 2) := by
  apply List.ext_getElem
  · simp only [List.length_set, List.length_eraseIdx, hj, if_true, List.length_append, List.length_take,
      List.length_cons, List.length_drop, Nat.min_def]; split_ifs <;> omega
  · intro n h1 h2
    simp only [List.getElem_set, List.getElem_eraseIdx, List.getElem_append, List.length_take,
      List.getElem_take, List.getElem_cons, List.getElem_drop]
    split_ifs <;> first | rfl | (exfalso; omega) | (congr 1; omega)

theorem split_two (M : List (Std.U64 × Std.U64)) (j : Nat) (hj : j + 1 < M.length) :
    M = M.take j ++ M[j] :: M[j + 1] :: M.drop (j + 2) := by
  conv_lhs => rw [← List.take_append_drop j M]
  rw [List.drop_eq_getElem_cons (by omega), List.drop_eq_getElem_cons (by omega)]

/-- Merging two neighbours that touch frees the same addresses and keeps every
range starting at or below its end. -/
theorem merge_spec (M : List (Std.U64 × Std.U64)) (j : Nat) (hj : j + 1 < M.length)
    (heq : M[j].2 = M[j + 1].1) (hwf : Wf M) :
    (∀ a, Cov ((M.eraseIdx (j + 1)).set j (M[j].1, M[j + 1].2)) a ↔ Cov M a) ∧
      Wf ((M.eraseIdx (j + 1)).set j (M[j].1, M[j + 1].2)) := by
  rw [merge_split M j hj]
  have hs := split_two M j hj
  have h0 : M[j].1.val ≤ M[j].2.val := hwf _ (List.getElem_mem _)
  have h1 : M[j + 1].1.val ≤ M[j + 1].2.val := hwf _ (List.getElem_mem _)
  have hv : M[j].2.val = M[j + 1].1.val := by rw [heq]
  constructor
  · intro a
    conv_rhs => rw [hs]
    simp only [cov_append, cov_cons]
    constructor
    · rintro (h | h | h)
      · exact Or.inl h
      · by_cases ha : a < M[j].2.val
        · exact Or.inr (Or.inl ⟨h.1, ha⟩)
        · exact Or.inr (Or.inr (Or.inl ⟨by omega, h.2⟩))
      · exact Or.inr (Or.inr (Or.inr h))
    · rintro (h | h | h | h)
      · exact Or.inl h
      · exact Or.inr (Or.inl ⟨h.1, by omega⟩)
      · exact Or.inr (Or.inl ⟨by omega, h.2⟩)
      · exact Or.inr (Or.inr h)
  · intro h hm
    simp only [List.mem_append, List.mem_cons] at hm
    rcases hm with hm | rfl | hm
    · exact hwf h (List.mem_of_mem_take hm)
    · dsimp only; omega
    · exact hwf h (List.mem_of_mem_drop hm)

#print axioms cov_insertIdx
#print axioms wf_insertIdx
#print axioms merge_spec

end NonosExtraction.IovaHoles
