/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Free ranges kept sorted and apart**, for the IOVA holes of
`src/hardware/broker/confine/iova_holes.rs` and the user DMA window of
`src/hardware/broker/va_window.rs`. `Apart l`: every range starts below
its end, and every range ends below the start of each range after it, so
the ranges are sorted, disjoint and no two touch. `insertIdx_split`: an
insert at an index is the prefix, the run, then the suffix.
`merge_shape`: erasing the run after `x` and widening `x` to its end
leaves the prefix and the suffix in place. `apart_append` and `apart_mid`:
when a list made of two parts, or of two parts around one range, is apart.
-/

import NonosExtraction.HolesDefRefinement
open Aeneas Aeneas.Std
namespace NonosExtraction.IovaHoles

abbrev Run := Std.U64 × Std.U64

def Apart (l : List Run) : Prop :=
  (∀ h ∈ l, h.1.val < h.2.val) ∧ l.Pairwise (fun x y => x.2.val < y.1.val)

theorem insertIdx_split (l : List Run) (i : Nat) (x : Run) (hi : i ≤ l.length) :
    l.insertIdx i x = l.take i ++ x :: l.drop i := by
  induction l generalizing i with
  | nil => simp at hi; subst hi; rfl
  | cons a t ih =>
    cases i with
    | zero => rfl
    | succ i => simp [List.insertIdx_succ_cons, ih i (by simp at hi; omega)]

theorem merge_shape (A B : List Run) (x n : Run) :
    ((A ++ x :: n :: B).eraseIdx (A.length + 1)).set A.length (x.1, n.2) = A ++ (x.1, n.2) :: B := by
  induction A with
  | nil => rfl
  | cons a t ih => simp [List.eraseIdx_cons_succ, ih]

theorem apart_append (A B : List Run) :
    Apart (A ++ B) ↔ Apart A ∧ Apart B ∧ ∀ x ∈ A, ∀ y ∈ B, x.2.val < y.1.val := by
  simp only [Apart, List.pairwise_append, List.mem_append]
  constructor
  · rintro ⟨h1, h2, h3, h4⟩
    exact ⟨⟨fun h hm => h1 h (Or.inl hm), h2⟩, ⟨fun h hm => h1 h (Or.inr hm), h3⟩, h4⟩
  · rintro ⟨⟨a1, a2⟩, ⟨b1, b2⟩, h4⟩
    exact ⟨fun h hm => hm.elim (a1 h) (b1 h), a2, b2, h4⟩

theorem apart_mid (A B : List Run) (m : Run) (hA : Apart A) (hB : Apart B) (hm : m.1.val < m.2.val)
    (hl : ∀ x ∈ A, x.2.val < m.1.val) (hr : ∀ y ∈ B, m.2.val < y.1.val) :
    Apart (A ++ m :: B) := by
  refine (apart_append _ _).2 ⟨hA, ⟨?_, ?_⟩, ?_⟩
  · intro h hh
    rcases List.mem_cons.1 hh with rfl | hh
    · exact hm
    · exact hB.1 h hh
  · exact List.pairwise_cons.2 ⟨hr, hB.2⟩
  · intro x hx y hy
    rcases List.mem_cons.1 hy with rfl | hy
    · exact hl x hx
    · have := hl x hx; have := hr y hy; omega

#print axioms insertIdx_split
#print axioms merge_shape
#print axioms apart_append
#print axioms apart_mid

end NonosExtraction.IovaHoles
