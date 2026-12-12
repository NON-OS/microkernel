/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

No page leaks (KvRun.lean): releasing every thought of a reachable state
leaves every page of the pool on the free list, each once.
-/
import Formal.Thought.KvRun.Release

namespace Formal.Thought.Kv

/-- Release thought 0 until none is left. -/
def releaseAll : Nat → St → St
  | 0, s => s
  | k + 1, s =>
    match release s 0 with
    | .ok s' => releaseAll k s'
    | .error _ => s

theorem release_all {s : St} (I : Inv s) :
    Inv (releaseAll s.ts.length s) ∧ (releaseAll s.ts.length s).ts = [] ∧ (releaseAll s.ts.length s).n = s.n := by
  generalize hk : s.ts.length = k
  induction k generalizing s with
  | zero => simp [releaseAll]; exact ⟨I, List.eq_nil_of_length_eq_zero hk⟩
  | succ k ih =>
    match hts : s.ts with
    | [] => simp [hts] at hk
    | t :: rest =>
      have e : release s 0 = .ok ⟨s.n, (drop s.n (s.refs, s.free) t).1, (drop s.n (s.refs, s.free) t).2, rest⟩ := by
        simp [release, hts]
      simp only [releaseAll, e]
      have I' := release_inv I e
      have := ih I' (by simp [hts] at hk; simpa using hk)
      exact this

theorem no_leak {s : St} (r : Reach s) :
    ∀ p, p < s.n → p ∈ (releaseAll s.ts.length s).free := by
  intro p hp
  obtain ⟨I, e, n⟩ := release_all (reach_inv r)
  apply (I.free_iff p).mpr
  rw [n, I.refs_cnt p, e]
  exact ⟨hp, by simp [cnt]⟩

theorem no_leak_once {s : St} (r : Reach s) : (releaseAll s.ts.length s).free.Nodup :=
  (release_all (reach_inv r)).1.free_nodup

end Formal.Thought.Kv
