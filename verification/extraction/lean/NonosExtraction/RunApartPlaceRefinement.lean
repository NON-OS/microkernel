/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Inserting a released range and merging it keeps the runs apart**.
`apart_place`: for runs that are apart, a nonempty range `[s, e)` none of
whose addresses is in a run, and an index `k` with every run before it
starting below `s` and every run from it on at or above `s`, the list
that results from inserting the range at `k` and merging it with the run
below when that run ends at `s`, and with the run above when that run
starts at `e`, is apart. `place_below`: when every run and `e` end at or
below a bound, so does every run of that list. `apart_top`: for runs that
are apart and end at or below `top`, taking the last run off when it ends
at `top` leaves runs that end below its start, and otherwise every run
already ends below `top`.
-/

import NonosExtraction.RunApartSidesRefinement
open Aeneas Aeneas.Std
namespace NonosExtraction.IovaHoles

theorem apart_place (L : List Run) (k : Nat) (s e : Std.U64) (hL : Apart L) (hse : s.val < e.val)
    (hpa : ∀ x ∈ L.take k, x.1.val < s.val) (hpb : ∀ y ∈ L.drop k, s.val ≤ y.1.val)
    (hfree : ∀ a, s.val ≤ a → a < e.val → ¬ Cov L a) (A0 B0 : List Run) (lo hi : Std.U64)
    (hleft : (A0 = L.take k ∧ lo = s ∧ ∀ p, (L.take k).getLast? = some p → p.2 ≠ s) ∨
      (∃ p, L.take k = A0 ++ [p] ∧ p.2 = s ∧ lo = p.1))
    (hright : (B0 = L.drop k ∧ hi = e ∧ ∀ n, (L.drop k).head? = some n → n.1 ≠ e) ∨
      (∃ n, L.drop k = n :: B0 ∧ n.1 = e ∧ hi = n.2)) :
    Apart (A0 ++ (lo, hi) :: B0) := by
  have hsplit := List.take_append_drop k L
  obtain ⟨hA, hB, -⟩ := (apart_append _ _).1 (hsplit ▸ hL)
  obtain ⟨hA0, hl, hlo⟩ := left_side (L.take k) A0 lo s hA hpa
    (fun x hx hc => hfree s (le_refl _) hse ⟨x, List.mem_of_mem_take hx, hc⟩) hleft
  obtain ⟨hB0, hr, hhi⟩ := right_side (L.drop k) B0 hi s e hB hpb
    (fun y hy hc => hfree y.1.val hc.1 hc.2
      ⟨y, List.mem_of_mem_drop hy, le_refl _, hB.1 y hy⟩) hright
  exact apart_mid A0 B0 (lo, hi) hA0 hB0 (by dsimp only; omega) hl hr

theorem place_below (L : List Run) (k : Nat) (e top : Std.U64) (hb : ∀ h ∈ L, h.2.val ≤ top.val)
    (he : e.val ≤ top.val) (A0 B0 : List Run) (lo hi : Std.U64)
    (hleft : A0 = L.take k ∨ ∃ p, L.take k = A0 ++ [p])
    (hright : (B0 = L.drop k ∧ hi = e) ∨ (∃ n, L.drop k = n :: B0 ∧ hi = n.2)) :
    ∀ h ∈ A0 ++ (lo, hi) :: B0, h.2.val ≤ top.val := by
  have hA : ∀ x ∈ A0, x ∈ L := by
    rcases hleft with rfl | ⟨p, hp⟩
    · exact fun x hx => List.mem_of_mem_take hx
    · exact fun x hx => List.mem_of_mem_take (hp ▸ List.mem_append_left _ hx)
  have hB : (∀ y ∈ B0, y ∈ L) ∧ hi.val ≤ top.val := by
    rcases hright with ⟨rfl, rfl⟩ | ⟨n, hn, rfl⟩
    · exact ⟨fun y hy => List.mem_of_mem_drop hy, he⟩
    · exact ⟨fun y hy => List.mem_of_mem_drop (hn ▸ List.mem_cons_of_mem _ hy),
        hb n (List.mem_of_mem_drop (hn ▸ List.mem_cons_self))⟩
  intro h hh
  rcases List.mem_append.1 hh with hh | hh
  · exact hb h (hA h hh)
  · rcases List.mem_cons.1 hh with rfl | hh
    · exact hB.2
    · exact hb h (hB.1 h hh)

theorem apart_top (F : List Run) (top : Std.U64) (hF : Apart F)
    (hb : ∀ h ∈ F, h.2.val ≤ top.val) :
    (∀ s, F.getLast? = some (s, top) → Apart F.dropLast ∧ ∀ h ∈ F.dropLast, h.2.val < s.val) ∧
      ((∀ p, F.getLast? = some p → p.2 ≠ top) → ∀ h ∈ F, h.2.val < top.val) := by
  rcases List.eq_nil_or_concat F with rfl | ⟨F', q, rfl⟩
  · simp
  rw [List.concat_eq_append] at *
  obtain ⟨hF', hq, hX⟩ := (apart_append F' [q]).1 hF
  refine ⟨fun s hs => ?_, fun hne => ?_⟩
  · simp only [List.getLast?_concat, Option.some.injEq] at hs; subst hs
    simp only [List.dropLast_concat]
    exact ⟨hF', fun h hh => hX h hh (s, top) (by simp)⟩
  · have hqt : q.2.val ≠ top.val := fun h => hne q (by simp) (UScalar.eq_of_val_eq h)
    have hq2 : q.2.val < top.val := by have := hb q (by simp); omega
    intro h hh
    rcases List.mem_append.1 hh with hh | hh
    · have := hX h hh q (by simp); have := hq.1 q (by simp); omega
    · simp at hh; subst hh; exact hq2

#print axioms apart_place
#print axioms place_below
#print axioms apart_top

end NonosExtraction.IovaHoles
