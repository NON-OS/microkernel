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
`apart_eraseIdx` and `apart_set_start`: removing a range, or moving its
start up and still below its end, keeps runs apart.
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

theorem apart_eraseIdx (l : List Run) (i : Nat) (h : Apart l) : Apart (l.eraseIdx i) :=
  ⟨fun x hx => h.1 x (List.mem_of_mem_eraseIdx hx), h.2.sublist (List.eraseIdx_sublist l i)⟩

theorem apart_set_start (l : List Run) (i : Nat) (a s e : Std.U64) (h : Apart l)
    (hi : l[i]? = some (a, e)) (has : a.val ≤ s.val) (hse : s.val < e.val) :
    Apart (l.set i (s, e)) := by
  obtain ⟨hil, hg⟩ := List.getElem?_eq_some_iff.1 hi
  have hl : l = l.take i ++ (a, e) :: l.drop (i + 1) := by
    rw [← hg, ← List.drop_eq_getElem_cons hil, List.take_append_drop]
  rw [List.set_eq_take_append_cons_drop, if_pos hil]
  rw [hl] at h
  obtain ⟨hA, hB, hX⟩ := (apart_append _ _).1 h
  have hB' := (apart_append [(a, e)] _).1 hB
  refine apart_mid _ _ (s, e) hA hB'.2.1 hse (fun x hx => ?_) (fun y hy => hB'.2.2 (a, e) (by simp) y hy)
  have := hX x hx (a, e) (by simp); dsimp only at this ⊢; omega

#print axioms apart_eraseIdx
#print axioms apart_set_start
#print axioms insertIdx_split
#print axioms merge_shape
#print axioms apart_append
#print axioms apart_mid

end NonosExtraction.IovaHoles
