/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Counting lemmas of the page rule (Kv.lean): how `cnt`, the number of
times the thoughts name a page, moves when a thought is added, replaced or
removed, and how `bump` and `List.set` change one count.
-/
import Formal.Thought.Kv

namespace Formal.Thought.Kv

theorem cnt_append (p : Nat) (ts : List (List Nat)) (t : List Nat) :
    cnt p (ts ++ [t]) = cnt p ts + t.count p := by
  induction ts with
  | nil => simp [cnt]
  | cons a as ih => simp [cnt] at ih ⊢; omega

theorem cnt_set (p : Nat) : ∀ (ts : List (List Nat)) (j : Nat) (t u : List Nat), ts[j]? = some t →
    cnt p (ts.set j u) + t.count p = cnt p ts + u.count p
  | [], _, _, _, h => by simp at h
  | a :: as, 0, t, u, h => by
    simp at h; subst h; simp [cnt]; omega
  | a :: as, j + 1, t, u, h => by
    have := cnt_set p as j t u (by simpa using h)
    simp [cnt] at this ⊢; omega

theorem cnt_erase (p : Nat) : ∀ (ts : List (List Nat)) (j : Nat) (t : List Nat), ts[j]? = some t →
    cnt p (ts.eraseIdx j) + t.count p = cnt p ts
  | [], _, _, h => by simp at h
  | a :: as, 0, t, h => by
    simp at h; subst h; simp [cnt]; omega
  | a :: as, j + 1, t, h => by
    have := cnt_erase p as j t (by simpa using h)
    simp [cnt] at this ⊢; omega

theorem count_le_cnt (p : Nat) : ∀ (ts : List (List Nat)) (t : List Nat), t ∈ ts → t.count p ≤ cnt p ts
  | [], _, h => by simp at h
  | a :: as, t, h => by
    simp at h
    rcases h with rfl | h
    · simp [cnt]
    · have := count_le_cnt p as t h
      simp [cnt] at this ⊢; omega

/-- Two thoughts at two indices both count toward `cnt`. -/
theorem two_le_cnt (p : Nat) : ∀ (ts : List (List Nat)) (j k : Nat) (a b : List Nat), j ≠ k →
    ts[j]? = some a → ts[k]? = some b → a.count p + b.count p ≤ cnt p ts
  | [], _, _, _, _, _, h, _ => by simp at h
  | x :: xs, 0, 0, _, _, hjk, _, _ => absurd rfl hjk
  | x :: xs, 0, k + 1, a, b, _, ha, hb => by
    simp at ha hb; subst ha
    have := count_le_cnt p xs b (List.mem_of_getElem? hb)
    simp [cnt] at this ⊢; omega
  | x :: xs, j + 1, 0, a, b, _, ha, hb => by
    simp at ha hb; subst hb
    have := count_le_cnt p xs a (List.mem_of_getElem? ha)
    simp [cnt] at this ⊢; omega
  | x :: xs, j + 1, k + 1, a, b, hjk, ha, hb => by
    have := two_le_cnt p xs j k a b (by omega) (by simpa using ha) (by simpa using hb)
    simp [cnt] at this ⊢; omega

theorem bump_spec : ∀ (r : Nat → Nat) (t : List Nat) (p : Nat), bump r t p = r p + t.count p
  | r, [], p => by simp [bump]
  | r, x :: t, p => by
    rw [bump, bump_spec _ t p]
    by_cases h : p = x
    · subst h; simp [upd]; omega
    · simp [upd, h, List.count_cons, Ne.symm h]

theorem count_set (x q : Nat) : ∀ (t : List Nat) (i p : Nat), t[i]? = some p →
    (t.set i q).count x + (if p = x then 1 else 0) = t.count x + (if q = x then 1 else 0)
  | [], _, _, h => by simp at h
  | a :: as, 0, p, h => by
    simp at h; subst h
    simp only [List.set_cons_zero, List.count_cons]
    by_cases h1 : a = x <;> by_cases h2 : q = x <;> simp [h1, h2]
  | a :: as, i + 1, p, h => by
    have := count_set x q as i p (by simpa using h)
    simp only [List.set_cons_succ, List.count_cons]
    omega

end Formal.Thought.Kv
