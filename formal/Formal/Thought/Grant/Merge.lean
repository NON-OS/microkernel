/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The label merge of narrow.rs (Grant.lean): a two-pointer walk over two sorted
label lists.

- mem_merge: the merge keeps exactly the labels in both;
- merge_incr: its output is sorted with no repeats, as `Grants::new` needs.
-/

namespace Formal.Thought.Grant

/-- Sorted with no repeats. -/
def Incr : List Nat → Prop
  | a :: b :: t => a < b ∧ Incr (b :: t)
  | _ => True

theorem incr_tail {x : Nat} {xs : List Nat} (h : Incr (x :: xs)) : Incr xs := by
  match xs, h with
  | [], _ => trivial
  | _ :: _, h => exact h.2

theorem incr_lt : ∀ {x : Nat} {xs : List Nat}, Incr (x :: xs) → ∀ z ∈ xs, x < z
  | _, [], _, _, hz => by simp at hz
  | x, y :: ys, h, z, hz => by
    simp at hz
    rcases hz with rfl | hz
    · exact h.1
    · exact Nat.lt_trans h.1 (incr_lt h.2 z hz)

theorem incr_cons {x : Nat} {t : List Nat} (hl : ∀ z ∈ t, x < z) (ht : Incr t) : Incr (x :: t) := by
  match t with
  | [] => trivial
  | y :: ys => exact ⟨hl y (by simp), ht⟩

/-- The loop of narrow.rs over the two sorted label lists. -/
def merge : List Nat → List Nat → List Nat
  | [], _ => []
  | _ :: _, [] => []
  | x :: xs, y :: ys =>
    if x = y then x :: merge xs ys
    else if x < y then merge xs (y :: ys)
    else merge (x :: xs) ys
termination_by a b => a.length + b.length

theorem mem_merge : ∀ (a b : List Nat), Incr a → Incr b → ∀ z, z ∈ merge a b ↔ z ∈ a ∧ z ∈ b
  | [], _, _, _, z => by simp [merge]
  | _ :: _, [], _, _, z => by simp [merge]
  | x :: xs, y :: ys, ha, hb, z => by
    have lx := incr_lt ha
    have ly := incr_lt hb
    by_cases e : x = y
    · subst e
      rw [merge, if_pos rfl]
      have ih := mem_merge xs ys (incr_tail ha) (incr_tail hb) z
      simp only [List.mem_cons, ih]
      by_cases hz : z = x
      · simp [hz]
      · simp [hz]
    · by_cases l : x < y
      · rw [merge, if_neg e, if_pos l, mem_merge xs (y :: ys) (incr_tail ha) hb z]
        simp only [List.mem_cons]
        constructor
        · rintro ⟨h1, h2⟩
          exact ⟨Or.inr h1, h2⟩
        · rintro ⟨rfl | h1, h2⟩
          · rcases h2 with rfl | h2
            · exact absurd rfl e
            · exact absurd (ly z h2) (by omega)
          · exact ⟨h1, h2⟩
      · rw [merge, if_neg e, if_neg l, mem_merge (x :: xs) ys ha (incr_tail hb) z]
        simp only [List.mem_cons]
        constructor
        · rintro ⟨h1, h2⟩
          exact ⟨h1, Or.inr h2⟩
        · rintro ⟨h1, rfl | h2⟩
          · rcases h1 with rfl | h1
            · exact absurd rfl e
            · exact absurd (lx z h1) (by omega)
          · exact ⟨h1, h2⟩
termination_by a b => a.length + b.length

theorem merge_incr : ∀ (a b : List Nat), Incr a → Incr b → Incr (merge a b)
  | [], _, _, _ => by simp [merge, Incr]
  | _ :: _, [], _, _ => by simp [merge, Incr]
  | x :: xs, y :: ys, ha, hb => by
    by_cases e : x = y
    · subst e
      rw [merge, if_pos rfl]
      refine incr_cons (fun z hz => ?_) (merge_incr xs ys (incr_tail ha) (incr_tail hb))
      exact incr_lt ha z ((mem_merge xs ys (incr_tail ha) (incr_tail hb) z).mp hz).1
    · by_cases l : x < y
      · rw [merge, if_neg e, if_pos l]
        exact merge_incr xs (y :: ys) (incr_tail ha) hb
      · rw [merge, if_neg e, if_neg l]
        exact merge_incr (x :: xs) ys ha (incr_tail hb)
termination_by a b => a.length + b.length

end Formal.Thought.Grant
