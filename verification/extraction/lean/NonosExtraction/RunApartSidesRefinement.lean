/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Each side of a released range stays apart from it**. A range `[s, e)`
goes between the runs that start below `s` and those that start at or
above it, none of them meeting the range. `left_side`: either the run
below does not end at `s`, and every run below ends before `s`, or it
does and is merged, and every run left below ends before its start.
`right_side`: the same for the run above, with `e` in place of `s`.
-/

import NonosExtraction.RunApartListRefinement
open Aeneas Aeneas.Std
namespace NonosExtraction.IovaHoles

/-- Ranges before the insert point end below `lo`. -/
theorem left_side (A A0 : List Run) (lo s : Std.U64) (hA : Apart A)
    (hpa : ∀ x ∈ A, x.1.val < s.val) (hfree : ∀ x ∈ A, ¬ (x.1.val ≤ s.val ∧ s.val < x.2.val))
    (hleft : (A0 = A ∧ lo = s ∧ ∀ p, A.getLast? = some p → p.2 ≠ s) ∨
      (∃ p, A = A0 ++ [p] ∧ p.2 = s ∧ lo = p.1)) :
    Apart A0 ∧ (∀ x ∈ A0, x.2.val < lo.val) ∧ lo.val ≤ s.val := by
  rcases hleft with ⟨rfl, hlo, hne⟩ | ⟨p, rfl, hp, rfl⟩
  · rw [hlo]
    refine ⟨hA, ?_, le_refl _⟩
    rcases List.eq_nil_or_concat A0 with rfl | ⟨A', p, rfl⟩
    · simp
    rw [List.concat_eq_append] at *
    · obtain ⟨-, -, hX⟩ := (apart_append A' [p]).1 hA
      have hpp : p.2.val ≤ s.val := by
        have := hfree p (by simp); have := hpa p (by simp); omega
      have hps : p.2 ≠ s := hne p (by simp)
      have hpv : p.2.val ≠ s.val := fun h => hps (UScalar.eq_of_val_eq h)
      intro x hx
      rcases List.mem_append.1 hx with hx | hx
      · have := hX x hx p (by simp); have := hpa p (by simp); omega
      · simp at hx; subst hx; omega
  · obtain ⟨hA0, hP, hX⟩ := (apart_append A0 [p]).1 hA
    refine ⟨hA0, fun x hx => hX x hx p (by simp), ?_⟩
    have := hP.1 p (by simp); rw [hp] at this; omega

/-- Ranges after the insert point start above `hi`. -/
theorem right_side (B B0 : List Run) (hi s e : Std.U64) (hB : Apart B)
    (hpb : ∀ y ∈ B, s.val ≤ y.1.val) (hfree : ∀ y ∈ B, ¬ (s.val ≤ y.1.val ∧ y.1.val < e.val))
    (hright : (B0 = B ∧ hi = e ∧ ∀ n, B.head? = some n → n.1 ≠ e) ∨
      (∃ n, B = n :: B0 ∧ n.1 = e ∧ hi = n.2)) :
    Apart B0 ∧ (∀ y ∈ B0, hi.val < y.1.val) ∧ e.val ≤ hi.val := by
  rcases hright with ⟨rfl, hhi, hne⟩ | ⟨n, rfl, hn, rfl⟩
  · rw [hhi]
    refine ⟨hB, ?_, le_refl _⟩
    cases B0 with
    | nil => simp
    | cons n B' =>
      have hn : n.1 ≠ e := hne n rfl
      have hnv : n.1.val ≠ e.val := fun h => hn (UScalar.eq_of_val_eq h)
      have h1 : e.val < n.1.val := by
        have := hfree n (by simp); have := hpb n (by simp); omega
      intro y hy
      rcases List.mem_cons.1 hy with rfl | hy
      · exact h1
      · have := List.rel_of_pairwise_cons hB.2 hy; have := hB.1 n (by simp); omega
  · refine ⟨⟨fun h hm => hB.1 h (by simp [hm]), (List.pairwise_cons.1 hB.2).2⟩,
      fun y hy => List.rel_of_pairwise_cons hB.2 hy, ?_⟩
    have := hB.1 n (by simp); rw [hn] at this; omega

#print axioms left_side
#print axioms right_side

end NonosExtraction.IovaHoles
