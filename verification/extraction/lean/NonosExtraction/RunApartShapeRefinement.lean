/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The two merges of a released range, as lists**. A range `(start, end)`
sits at index `k`, after the runs `A` and before the runs `B`.
`next_shape`: the merge with the run above either leaves the list as it
is, when no run above starts at `end`, or replaces the range and that run
by one range from `start` to the end of that run. `prev_shape`: the merge
with the run below either leaves the list as it is, when no run below
ends at `start`, or replaces that run and the range by one range from the
start of that run.
-/

import NonosExtraction.RunApartListRefinement
open Aeneas Aeneas.Std
namespace NonosExtraction.IovaHoles

theorem next_shape (A B v v1 : List Run) (k : Nat) (start end1 : Std.U64) (hk : A.length = k)
    (hv : v = A ++ (start, end1) :: B) (hat : k < v.length)
    (hsh : (∃ hj : k + 1 < v.length, (v[k + 1]'hj).1 = end1 ∧
        v1 = (v.eraseIdx (k + 1)).set k ((v[k]'hat).1, (v[k + 1]'hj).2)) ∨
      ((∀ hj : k + 1 < v.length, (v[k + 1]'hj).1 ≠ end1) ∧ v1 = v)) :
    ∃ B0 hi, v1 = A ++ (start, hi) :: B0 ∧
      ((B0 = B ∧ hi = end1 ∧ ∀ n, B.head? = some n → n.1 ≠ end1) ∨
        (∃ n, B = n :: B0 ∧ n.1 = end1 ∧ hi = n.2)) := by
  subst hk hv
  have hx : (A ++ (start, end1) :: B)[A.length]'hat = (start, end1) := by simp
  have hnth : ∀ n B', B = n :: B' →
      ∃ hj : A.length + 1 < (A ++ (start, end1) :: B).length,
        (A ++ (start, end1) :: B)[A.length + 1]'hj = n := by
    intro n B' hB
    subst hB
    exact ⟨by simp, by rw [List.getElem_append_right (by omega)]; simp⟩
  rcases hsh with ⟨hj, hn, hv1⟩ | ⟨hno, rfl⟩
  · cases B with
    | nil => simp at hj
    | cons n B' =>
      obtain ⟨_, e1⟩ := hnth n B' rfl
      refine ⟨B', n.2, ?_, Or.inr ⟨n, rfl, by rw [← e1]; exact hn, rfl⟩⟩
      rw [hv1]
      simp only [hx, e1]
      exact merge_shape A B' (start, end1) n
  · refine ⟨B, end1, rfl, Or.inl ⟨rfl, rfl, fun n hn => ?_⟩⟩
    obtain ⟨B', hB⟩ := List.head?_eq_some_iff.1 hn
    obtain ⟨hj, e1⟩ := hnth n B' hB
    rw [← e1]; exact hno hj

theorem prev_shape (A B0 v1 v2 : List Run) (k : Nat) (start hi : Std.U64) (hk : A.length = k)
    (hv1 : v1 = A ++ (start, hi) :: B0)
    (hsh : (∃ j, ∃ hj : j + 1 < v1.length, k = j + 1 ∧ (v1[j]'(by omega)).2 = start ∧
        v2 = (v1.eraseIdx (j + 1)).set j ((v1[j]'(by omega)).1, (v1[j + 1]'hj).2)) ∨
      ((∀ j (hj : j + 1 < v1.length), k = j + 1 → (v1[j]'(by omega)).2 ≠ start) ∧ v2 = v1)) :
    ∃ A0 lo, v2 = A0 ++ (lo, hi) :: B0 ∧
      ((A0 = A ∧ lo = start ∧ ∀ p, A.getLast? = some p → p.2 ≠ start) ∨
        (∃ p, A = A0 ++ [p] ∧ p.2 = start ∧ lo = p.1)) := by
  subst hk hv1
  have hprev : ∀ A' p, A = A' ++ [p] →
      ∃ hj : A'.length + 1 < (A ++ (start, hi) :: B0).length, A.length = A'.length + 1 ∧
        (A ++ (start, hi) :: B0)[A'.length]'(by omega) = p ∧
        (A ++ (start, hi) :: B0)[A'.length + 1]'hj = (start, hi) := by
    intro A' p hA'
    subst hA'
    refine ⟨by simp, by simp, by simp, ?_⟩
    rw [List.getElem_append_right (by simp)]; simp
  rcases hsh with ⟨j, hj, hj1, hp, hv2⟩ | ⟨hno, rfl⟩
  · rcases List.eq_nil_or_concat A with rfl | ⟨A', p, hA'⟩
    · simp at hj1
    · rw [List.concat_eq_append] at hA'
      obtain ⟨_, hl, e0, e1⟩ := hprev A' p hA'
      obtain rfl : j = A'.length := by omega
      refine ⟨A', p.1, ?_, Or.inr ⟨p, hA', by rw [← e0]; exact hp, rfl⟩⟩
      rw [hv2]
      simp only [e0, e1]
      subst hA'
      simpa using merge_shape A' B0 p (start, hi)
  · refine ⟨A, start, rfl, Or.inl ⟨rfl, rfl, fun p hp => ?_⟩⟩
    obtain ⟨A', hA'⟩ := List.getLast?_eq_some_iff.1 hp
    obtain ⟨hj, hl, e0, -⟩ := hprev A' p hA'
    rw [← e0]; exact hno A'.length hj hl

#print axioms next_shape
#print axioms prev_shape

end NonosExtraction.IovaHoles
