/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The invariant of the page rule from `init`, the new thought (`spawn`) and
`fork` (KvInv.lean), with the lemmas on duplicate-free page lists they
use.
-/
import Formal.Thought.Kv.Count

namespace Formal.Thought.Kv

theorem nodup_count : ∀ {t : List Nat}, t.Nodup → ∀ x, t.count x ≤ 1
  | [], _, _ => by simp
  | a :: as, h, x => by
    rw [List.nodup_cons] at h
    have ih := nodup_count h.2 x
    by_cases e : a = x
    · subst e
      simp [List.count_cons, List.count_eq_zero_of_not_mem h.1]
    · simp [List.count_cons, e]; exact ih

theorem count_nodup : ∀ {t : List Nat}, (∀ x, t.count x ≤ 1) → t.Nodup
  | [], _ => List.nodup_nil
  | a :: as, h => by
    rw [List.nodup_cons]
    have ha := h a
    simp [List.count_cons] at ha
    refine ⟨fun m => ?_, count_nodup fun x => ?_⟩
    · have := List.count_pos_iff.mpr m; omega
    · have := h x; simp [List.count_cons] at this; split at this <;> omega

theorem named_pos {s : St} (I : Inv s) {t : List Nat} (ht : t ∈ s.ts) {p : Nat} (hp : p ∈ t) : 1 ≤ s.refs p := by
  rw [I.refs_cnt]
  have := count_le_cnt p s.ts t ht
  have := List.count_pos_iff.mpr hp
  omega

theorem free_unnamed {s : St} (I : Inv s) {q : Nat} (hq : q ∈ s.free) {t : List Nat} (ht : t ∈ s.ts) : q ∉ t :=
  fun m => by have := named_pos I ht m; have := ((I.free_iff q).mp hq).2; omega

theorem init_inv (n : Nat) : Inv (init n) where
  refs_cnt := by simp [init, cnt]
  free_iff := by simp [init]
  free_nodup := by simp only [init]; exact List.nodup_range ..
  t_nodup := by simp [init]
  t_lt := by simp [init]
  bound := by simp [init, MAX]

/-- `Kv::EMPTY`, a new thought with no page. -/
def spawn (s : St) : St := { s with ts := s.ts ++ [[]] }

theorem spawn_inv {s : St} (I : Inv s) : Inv (spawn s) where
  refs_cnt := fun p => by simp [spawn, cnt_append, I.refs_cnt p]
  free_iff := I.free_iff
  free_nodup := I.free_nodup
  t_nodup := fun t ht => by
    simp [spawn] at ht; rcases ht with ht | rfl
    · exact I.t_nodup t ht
    · exact List.nodup_nil
  t_lt := fun t ht => by
    simp [spawn] at ht; rcases ht with ht | rfl
    · exact I.t_lt t ht
    · simp
  bound := I.bound

theorem fork_inv {s s' : St} {j : Nat} (I : Inv s) (h : fork s j = .ok s') : Inv s' := by
  unfold fork at h
  split at h
  · contradiction
  · rename_i t ht
    split at h
    · contradiction
    · rename_i hany
      cases h
      have tm := List.mem_of_getElem? ht
      have lo : ∀ p, t.count p ≤ s.refs p := fun p => by
        rw [I.refs_cnt]; exact count_le_cnt p s.ts t tm
      exact {
        refs_cnt := fun p => by simp only [bump_spec, cnt_append, I.refs_cnt p]
        free_iff := fun p => by
          simp only [bump_spec]; have := lo p; rw [I.free_iff p]; omega
        free_nodup := I.free_nodup
        t_nodup := fun u hu => by
          simp at hu; rcases hu with hu | rfl
          · exact I.t_nodup u hu
          · exact I.t_nodup _ tm
        t_lt := fun u hu => by
          simp at hu; rcases hu with hu | rfl
          · exact I.t_lt u hu
          · exact I.t_lt _ tm
        bound := fun p => by
          simp only [bump_spec]
          by_cases m : p ∈ t
          · have c1 := nodup_count (I.t_nodup t tm) p
            have hl := I.t_lt t tm p m
            have nb : ¬ MAX ≤ shares s p := by
              intro hb; apply hany; simp only [List.any_eq_true, decide_eq_true_eq]; exact ⟨p, m, hb⟩
            simp [shares, hl] at nb
            omega
          · rw [List.count_eq_zero_of_not_mem m]; simpa using I.bound p }

end Formal.Thought.Kv
