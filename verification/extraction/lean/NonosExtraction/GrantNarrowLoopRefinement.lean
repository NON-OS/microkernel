/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**The label loop of src/thought/grant/narrow.rs is the model merge (M-3, F-15).**
`narrow_loop_refines`: the two-pointer loop over two label slices returns
exactly `Formal.Thought.Grant.merge` of them, the labels both hold. The
grants around it are in GrantNarrowRefinement.
-/

import NonosExtraction.ModThoughtGrantNarrow.Funs
import Formal.Thought.Grant

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_grant_narrow
open Formal.Thought.Grant (merge)

set_option linter.hashCommand false

namespace NonosExtraction.GrantNarrow

abbrev nums (l : List Std.U64) : List Nat := l.map (·.val)

theorem drop_cons (s : Slice Std.U64) (i : Nat) (h : i < s.length) :
    (nums s.val).drop i = (s.val[i]'h).val :: (nums s.val).drop (i + 1) := by
  rw [List.drop_eq_getElem_cons (by simpa [nums] using h)]
  simp [nums]

theorem merge_cons (x y : Nat) (xs ys : List Nat) : merge (x :: xs) (y :: ys) =
    if x = y then x :: merge xs ys else if x < y then merge xs (y :: ys) else merge (x :: xs) ys := by
  rw [merge]

/-- After `i` labels of `a` and `j` of `b`: what is kept, then the merge of the
    rest, is the merge of both. -/
def Inv (a b : Slice Std.U64) (x : alloc.vec.Vec Std.U64 × Std.Usize × Std.Usize) : Prop :=
  x.2.1.val ≤ a.length ∧ x.2.2.val ≤ b.length ∧ x.1.length ≤ x.2.1.val ∧
  nums x.1.val ++ merge ((nums a.val).drop x.2.1.val) ((nums b.val).drop x.2.2.val) =
    merge (nums a.val) (nums b.val)

theorem narrow_loop_refines (a b : Slice Std.U64)
    (x : alloc.vec.Vec Std.U64 × Std.Usize × Std.Usize) (hx : Inv a b x) :
    thought.grant.narrow.narrow_loop a b x.1 x.2.1 x.2.2 ⦃ r =>
      nums r.val = merge (nums a.val) (nums b.val) ⦄ := by
  unfold thought.grant.narrow.narrow_loop
  apply loop.spec_decr_nat (measure := fun y => a.length + b.length + 2 - y.2.1.val - y.2.2.val)
    (inv := Inv a b)
  · rintro ⟨kept, i, j⟩ ⟨h1, h2, h3, h4⟩
    dsimp only at h1 h2 h3 h4
    unfold thought.grant.narrow.narrow_loop.body
    by_cases hi : i < a.len
    · by_cases hj : j < b.len
      · simp only [hi, hj, if_true]
        step as ⟨x, hx⟩
        step as ⟨y, hy⟩
        rw [drop_cons a i.val (by scalar_tac), drop_cons b j.val (by scalar_tac), merge_cons,
          ← hx, ← hy] at h4
        by_cases e : x = y
        · simp only [e, if_true] at h4 ⊢
          step*
          refine ⟨⟨by scalar_tac, by scalar_tac, ?_, ?_⟩, by scalar_tac⟩
          · simp only [alloc.vec.Vec.length] at h3 ⊢; simp [labels1_post]; scalar_tac
          · rw [labels1_post, i5_post, j1_post]; simpa [nums] using h4
        · have e' : x.val ≠ y.val := fun h => e (UScalar.eq_of_val_eq h)
          simp only [e, e', if_false] at h4 ⊢
          by_cases lt : x < y
          · have lt' : x.val < y.val := by scalar_tac
            simp only [lt, lt', if_true] at h4 ⊢
            step*
            refine ⟨⟨by scalar_tac, h2, by scalar_tac, ?_⟩, by scalar_tac⟩
            rw [i5_post, drop_cons b j.val (by scalar_tac), ← hy]; exact h4
          · have lt' : ¬ x.val < y.val := by scalar_tac
            simp only [lt, lt', if_false] at h4 ⊢
            step*
            refine ⟨⟨h1, by scalar_tac, h3, ?_⟩, by scalar_tac⟩
            rw [j1_post, drop_cons a i.val (by scalar_tac), ← hx]; exact h4
      · simp only [hi, hj, if_true, if_false]
        rw [List.drop_of_length_le (l := nums b.val) (by simp [nums]; scalar_tac)] at h4
        rw [drop_cons a i.val (by scalar_tac)] at h4
        simpa [merge] using h4
    · simp only [hi, if_false]
      rw [List.drop_of_length_le (l := nums a.val) (by simp [nums]; scalar_tac)] at h4
      simpa [merge] using h4
  · exact hx

#print axioms narrow_loop_refines

end NonosExtraction.GrantNarrow
