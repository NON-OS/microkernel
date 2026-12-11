/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How a sum of credit over distinct addresses moves when one address is
credited or cleared. The solvency proof of the ledger rests on these two.
-/

import Formal.Nox.Ledger

namespace Formal.Nox

theorem sumOn_bump_notin (f : Addr → Nat) (a v : Nat) :
    ∀ L : List Addr, a ∉ L → sumOn (bump f a v) L = sumOn f L
  | [], _ => rfl
  | b :: l, h => by
    have hb : b ≠ a := fun e => h (e ▸ List.mem_cons_self b l)
    have hl : a ∉ l := fun m => h (List.mem_cons_of_mem b m)
    simp [sumOn, bump, hb, sumOn_bump_notin f a v l hl]

/-- Crediting `v` to one address raises a sum over distinct addresses by
at most `v`. -/
theorem sumOn_bump (f : Addr → Nat) (a v : Nat) :
    ∀ L : List Addr, L.Nodup → sumOn (bump f a v) L ≤ sumOn f L + v
  | [], _ => Nat.zero_le _
  | b :: l, h => by
    have hn := List.nodup_cons.mp h
    by_cases hb : b = a
    · subst hb
      have e := sumOn_bump_notin f b v l hn.1
      simp only [sumOn, bump, if_pos rfl, ite_true] at e ⊢
      omega
    · have ih := sumOn_bump f a v l hn.2
      simp only [sumOn, bump, if_neg hb] at ih ⊢
      omega

theorem sumOn_clear (f : Addr → Nat) (a : Addr) :
    ∀ L : List Addr, sumOn (clear f a) L = sumOn f (L.filter (· ≠ a))
  | [] => rfl
  | b :: l => by
    by_cases hb : b = a
    · subst hb; simp [sumOn, clear, sumOn_clear f b l]
    · simp [sumOn, clear, hb, sumOn_clear f a l, List.filter_cons]

/-- Clearing an address takes its whole credit out of any sum that could
have included it: the cleared sum plus that credit is a sum over distinct
addresses. -/
theorem sumOn_clear_le (f : Addr → Nat) (a : Addr) (L : List Addr) (h : L.Nodup) :
    ∃ L' : List Addr, L'.Nodup ∧ sumOn (clear f a) L + f a = sumOn f L' := by
  refine ⟨a :: L.filter (· ≠ a), ?_, ?_⟩
  · refine List.nodup_cons.mpr ⟨?_, h.filter _⟩
    intro m
    simpa using (List.mem_filter.mp m).2
  · rw [sumOn_clear]; simp only [sumOn]; omega

end Formal.Nox
