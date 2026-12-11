/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`release` keeps the invariant of the page rule (KvRun.lean), and the states
reached from `init` by spawn, fork, write, append and release all hold
it.
-/
import Formal.Thought.KvInv

namespace Formal.Thought.Kv

theorem drop_spec (n : Nat) (rest : List (List Nat)) : ∀ (todo : List Nat) (r : Nat → Nat) (f : List Nat),
    (∀ x, r x = cnt x rest + todo.count x) → (∀ x, x ∈ f ↔ x < n ∧ r x = 0) → f.Nodup →
    (∀ x ∈ todo, x < n) →
    (∀ x, (drop n (r, f) todo).1 x = cnt x rest) ∧ (∀ x, x ∈ (drop n (r, f) todo).2 ↔ x < n ∧ (drop n (r, f) todo).1 x = 0) ∧
      (drop n (r, f) todo).2.Nodup ∧ (∀ x, (drop n (r, f) todo).1 x ≤ r x)
  | [], r, f, hr, hf, nd, _ => ⟨by simpa using hr, hf, nd, fun _ => Nat.le_refl _⟩
  | p :: todo, r, f, hr, hf, nd, hl => by
    have pl := hl p (by simp)
    have rp : r p = cnt p rest + todo.count p + 1 := by rw [hr p]; simp [List.count_cons]; omega
    have pf : p ∉ f := fun m => by have := ((hf p).mp m).2; omega
    have cond : p < n ∧ 0 < r p := ⟨pl, by omega⟩
    simp only [drop, if_pos cond]
    have r' : ∀ x, upd r p (r p - 1) x = cnt x rest + todo.count x := fun x => by
      by_cases e : x = p
      · subst e; simp [upd]; omega
      · simp [upd, e]; rw [hr x]; simp [List.count_cons, Ne.symm e]
    have f' : ∀ x, x ∈ (if r p - 1 = 0 then p :: f else f) ↔ x < n ∧ upd r p (r p - 1) x = 0 := fun x => by
      by_cases e : x = p
      · subst e; by_cases z : r x - 1 = 0 <;> simp [z, upd, pl, pf]
      · have := hf x
        by_cases z : r p - 1 = 0 <;> simp [z, upd, e, this]
    have nd' : (if r p - 1 = 0 then p :: f else f).Nodup := by
      by_cases z : r p - 1 = 0 <;> simp [z, nd, pf]
    obtain ⟨a, b, c, d⟩ := drop_spec n rest todo _ _ r' f' nd' (fun x hx => hl x (by simp [hx]))
    refine ⟨a, b, c, fun x => Nat.le_trans (d x) ?_⟩
    by_cases e : x = p
    · subst e; simp [upd]
    · simp [upd, e]

theorem release_inv {s s' : St} {j : Nat} (I : Inv s) (h : release s j = .ok s') : Inv s' := by
  unfold release at h
  split at h
  · contradiction
  · rename_i t ht
    cases h
    have tm := List.mem_of_getElem? ht
    obtain ⟨a, b, c, d⟩ := drop_spec s.n (s.ts.eraseIdx j) t s.refs s.free
      (fun x => by rw [I.refs_cnt x, ← cnt_erase x s.ts j t ht]) I.free_iff I.free_nodup (I.t_lt t tm)
    exact {
      refs_cnt := a
      free_iff := b
      free_nodup := c
      t_nodup := fun u hu => I.t_nodup u (List.mem_of_mem_eraseIdx hu)
      t_lt := fun u hu => I.t_lt u (List.mem_of_mem_eraseIdx hu)
      bound := fun x => Nat.le_trans (d x) (I.bound x) }

inductive Reach : St → Prop
  | init (n : Nat) : Reach (init n)
  | spawn {s : St} : Reach s → Reach (spawn s)
  | fork {s s' : St} {j : Nat} : Reach s → fork s j = .ok s' → Reach s'
  | write {s s' : St} {j i : Nat} {w : W} : Reach s → write s j i = .ok (s', w) → Reach s'
  | append {s s' : St} {j q : Nat} : Reach s → append s j = .ok (s', q) → Reach s'
  | release {s s' : St} {j : Nat} : Reach s → release s j = .ok s' → Reach s'

theorem reach_inv {s : St} (h : Reach s) : Inv s := by
  induction h with
  | init n => exact init_inv n
  | spawn _ ih => exact spawn_inv ih
  | fork _ e ih => exact fork_inv ih e
  | write _ e ih => exact write_inv ih e
  | append _ e ih => exact append_inv ih e
  | release _ e ih => exact release_inv ih e

end Formal.Thought.Kv
