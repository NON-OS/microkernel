/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`write` keeps the invariant of the page rule (KvInv.lean): in place on a
page with one share, or a copy to the head of the free list that moves
one share from the old page to the new one.
-/
import Formal.Thought.KvInv.Base

namespace Formal.Thought.Kv

theorem write_inv {s s' : St} {j i : Nat} {w : W} (I : Inv s) (h : write s j i = .ok (s', w)) : Inv s' := by
  unfold write at h
  split at h
  · contradiction
  · rename_i t ht
    split at h
    · contradiction
    · rename_i p hp
      split at h
      · cases h; exact I
      · rename_i hsh
        split at h
        · contradiction
        · rename_i q rest hf
          cases h
          have tm := List.mem_of_getElem? ht
          have pm := List.mem_of_getElem? hp
          have pl := I.t_lt t tm p pm
          have p2 : 2 ≤ s.refs p := by simp [shares, pl] at hsh; omega
          have qf : q ∈ s.free := by rw [hf]; simp
          have q0 := ((I.free_iff q).mp qf)
          have pq : p ≠ q := fun e => by subst e; omega
          have qt : q ∉ t := free_unnamed I qf tm
          have nd := I.free_nodup
          rw [hf, List.nodup_cons] at nd
          have hr : ∀ x, upd (upd s.refs q 1) p (upd s.refs q 1 p - 1) x =
              s.refs x + (if q = x then 1 else 0) - (if p = x then 1 else 0) := fun x => by
            by_cases e1 : x = p
            · subst e1; simp [upd, pq, Ne.symm pq]
            · by_cases e2 : x = q
              · subst e2; simp [upd, e1, q0.2, pq]
              · simp [upd, e1, e2, Ne.symm e1, Ne.symm e2]
          exact {
            refs_cnt := fun x => by
              dsimp only
              rw [hr x, I.refs_cnt x]
              have a := cnt_set x s.ts j t (t.set i q) ht
              have b := count_set x q t i p hp
              have hp2 : 2 ≤ cnt p s.ts := by rw [← I.refs_cnt]; exact p2
              by_cases e1 : p = x
              · subst e1
                simp only [if_true, Ne.symm pq, if_false] at b ⊢
                omega
              · by_cases e2 : q = x
                · subst e2; simp only [e1, if_true, if_false] at b ⊢; omega
                · simp only [e1, e2, if_false] at b ⊢; omega
            free_iff := fun x => by
              dsimp only
              rw [hr x]
              constructor
              · intro hx
                have := (I.free_iff x).mp (by rw [hf]; exact List.mem_cons_of_mem q hx)
                have xq : x ≠ q := fun e => by subst e; exact nd.1 hx
                have xp : x ≠ p := fun e => by subst e; omega
                simp [Ne.symm xq, Ne.symm xp]; exact this
              · rintro ⟨xl, x0⟩
                by_cases e1 : x = p
                · subst e1; simp [Ne.symm pq] at x0; omega
                · by_cases e2 : x = q
                  · subst e2; simp [pq] at x0
                  · simp [Ne.symm e1, Ne.symm e2] at x0
                    have := (I.free_iff x).mpr ⟨xl, x0⟩
                    rw [hf] at this; simp at this; rcases this with e | m
                    · exact absurd e e2
                    · exact m
            free_nodup := nd.2
            t_nodup := fun u hu => by
              rcases List.mem_or_eq_of_mem_set hu with hu | rfl
              · exact I.t_nodup u hu
              · apply count_nodup; intro x
                have b := count_set x q t i p hp
                have c := nodup_count (I.t_nodup t tm) x
                have cq := List.count_eq_zero_of_not_mem qt
                split at b <;> split at b <;> subst_vars <;> omega
            t_lt := fun u hu x hx => by
              rcases List.mem_or_eq_of_mem_set hu with hu | rfl
              · exact I.t_lt u hu x hx
              · rcases List.mem_or_eq_of_mem_set hx with hx | rfl
                · exact I.t_lt t tm x hx
                · exact q0.1
            bound := fun x => by
              dsimp only; rw [hr x]; have := I.bound x
              by_cases e2 : q = x
              · subst e2; simp [q0.2, pq, MAX]
              · simp only [e2, if_false]; omega }

end Formal.Thought.Kv
