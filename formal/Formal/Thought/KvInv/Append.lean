/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`append` keeps the invariant of the page rule (KvInv.lean): the head of the
free list becomes the last page of the thought, with one share.
-/
import Formal.Thought.KvInv.Base

namespace Formal.Thought.Kv

theorem append_inv {s s' : St} {j q : Nat} (I : Inv s) (h : append s j = .ok (s', q)) : Inv s' := by
  unfold append at h
  split at h
  · contradiction
  · rename_i t ht
    split at h
    · contradiction
    · rename_i q' rest hf
      cases h
      have tm := List.mem_of_getElem? ht
      have qf : q ∈ s.free := by rw [hf]; simp
      have q0 := (I.free_iff q).mp qf
      have qt : q ∉ t := free_unnamed I qf tm
      have nd := I.free_nodup
      rw [hf, List.nodup_cons] at nd
      have hr : ∀ x, upd s.refs q 1 x = s.refs x + (if q = x then 1 else 0) := fun x => by
        simp only [upd]; by_cases e : x = q
        · subst e; simp [q0.2]
        · simp [e, Ne.symm e]
      exact {
        refs_cnt := fun x => by
          dsimp only
          rw [hr x, I.refs_cnt x]
          have a := cnt_set x s.ts j t (t ++ [q]) ht
          simp [List.count_append, List.count_cons] at a
          split at a <;> simp_all <;> omega
        free_iff := fun x => by
          dsimp only
          rw [hr x]
          constructor
          · intro hx
            have := (I.free_iff x).mp (by rw [hf]; exact List.mem_cons_of_mem q hx)
            have xq : q ≠ x := fun e => by subst e; exact nd.1 hx
            simp [xq]; exact this
          · rintro ⟨xl, x0⟩
            by_cases e : q = x
            · simp [e] at x0
            · simp [e] at x0
              have := (I.free_iff x).mpr ⟨xl, x0⟩
              rw [hf] at this; simp at this; rcases this with e' | m
              · exact absurd e'.symm e
              · exact m
        free_nodup := nd.2
        t_nodup := fun u hu => by
          rcases List.mem_or_eq_of_mem_set hu with hu | rfl
          · exact I.t_nodup u hu
          · apply count_nodup; intro x
            have c := nodup_count (I.t_nodup t tm) x
            simp [List.count_append, List.count_cons]
            by_cases e : q = x
            · subst e; rw [List.count_eq_zero_of_not_mem qt]; simp
            · simp [e]; exact c
        t_lt := fun u hu x hx => by
          rcases List.mem_or_eq_of_mem_set hu with hu | rfl
          · exact I.t_lt u hu x hx
          · simp at hx; rcases hx with hx | rfl
            · exact I.t_lt t tm x hx
            · exact q0.1
        bound := fun x => by
          dsimp only; rw [hr x]; have := I.bound x
          by_cases e : q = x
          · subst e; simp [q0.2, MAX]
          · simp [e]; exact this }

end Formal.Thought.Kv
