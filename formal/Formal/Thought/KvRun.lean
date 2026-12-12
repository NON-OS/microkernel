/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Fork isolation over every reachable state of the page rule (F-14, TH-6).

- release_inv (KvRun/Release.lean): release keeps the invariant (KvInv.lean
  has the others);
- reach_inv (KvRun/Release.lean): every state reached from `init` by spawn,
  fork, write, append and release holds it;
- fork_shares: a fork child names exactly the pages of its parent and takes
  no free page (no byte copied, none allocated);
- write_isolated: the page a write goes to (in place, or the fresh page of a
  copy) is named by no other thought, and no other thought changes;
- reach_isolated: the same over any sequence of calls;
- no_leak (KvRun/Leak.lean): releasing every thought of a reachable state
  leaves every page of the pool on the free list, each once;
- a_copy_happens: the statements are not empty.

The Rust fork, write, append and release are these calls
(verification/extraction, KvForkRefinement and the Kv files beside it).
Out of scope (the row stays partial): that `Pool::new` is `init`; a kernel
caller (none on main); the page copy the caller makes; the timings of TH-1
and TH-3.
-/
import Formal.Thought.KvRun.Release
import Formal.Thought.KvRun.Leak

namespace Formal.Thought.Kv

theorem fork_shares {s s' : St} {j : Nat} (h : fork s j = .ok s') :
    ∃ t, s.ts[j]? = some t ∧ s'.ts = s.ts ++ [t] ∧ s'.free = s.free ∧ s'.n = s.n := by
  unfold fork at h
  split at h
  · contradiction
  · rename_i t ht
    split at h
    · contradiction
    · cases h; exact ⟨t, ht, rfl, rfl, rfl⟩

/-- The page a write goes to. -/
def W.dst : W → Nat
  | .inPlace p => p
  | .copy _ q => q

theorem write_isolated {s s' : St} {j i : Nat} {w : W} (I : Inv s) (h : write s j i = .ok (s', w)) :
    (∀ k, k ≠ j → s'.ts[k]? = s.ts[k]?) ∧ (∀ k, k ≠ j → ∀ b, s'.ts[k]? = some b → w.dst ∉ b) ∧
      ∃ t, s'.ts[j]? = some t ∧ w.dst ∈ t := by
  unfold write at h
  split at h
  · contradiction
  · rename_i t ht
    split at h
    · contradiction
    · rename_i p hp
      have tm := List.mem_of_getElem? ht
      have pm := List.mem_of_getElem? hp
      split at h
      · rename_i hsh
        cases h
        refine ⟨fun _ _ => rfl, fun k hk b hb m => ?_, t, ht, pm⟩
        have m : p ∈ b := m
        have two := two_le_cnt p s.ts j k t b (Ne.symm hk) ht hb
        have c1 := List.count_pos_iff.mpr pm
        have c2 := List.count_pos_iff.mpr m
        have := I.refs_cnt p
        simp [shares, I.t_lt t tm p pm] at hsh
        omega
      · split at h
        · contradiction
        · rename_i q rest hf
          cases h
          have qf : q ∈ s.free := by rw [hf]; simp
          refine ⟨fun k hk => List.getElem?_set_ne (Ne.symm hk), fun k hk b hb m => ?_, t.set i q, ?_, ?_⟩
          · rw [List.getElem?_set_ne (Ne.symm hk)] at hb
            exact free_unnamed I qf (List.mem_of_getElem? hb) (show q ∈ b from m)
          · have jl : j < s.ts.length := (List.getElem?_eq_some_iff.mp ht).1
            simp [List.getElem?_set, jl]
          · have il : i < t.length := (List.getElem?_eq_some_iff.mp hp).1
            show q ∈ t.set i q
            have g : (t.set i q)[i]? = some q := by simp [List.getElem?_set, il]
            exact List.mem_of_getElem? g

theorem reach_isolated {s s' : St} {j i : Nat} {w : W} (r : Reach s) (h : write s j i = .ok (s', w)) :
    ∀ k, k ≠ j → ∀ b, s'.ts[k]? = some b → w.dst ∉ b :=
  (write_isolated (reach_inv r) h).2.1


/-- Not empty: a thought with one page forks, and a write by the child
copies page 0 to page 1. -/
theorem a_copy_happens : ∃ s s', Reach s ∧ write s 1 0 = .ok (s', .copy 0 1) := by
  have r1 := Reach.spawn (Reach.init 2)
  have e2 : append (spawn (init 2)) 0 = .ok (⟨2, upd (fun _ => 0) 0 1, [1], [[0]]⟩, 0) := rfl
  have r2 := Reach.append r1 e2
  have e3 : fork ⟨2, upd (fun _ => 0) 0 1, [1], [[0]]⟩ 0 =
      .ok ⟨2, bump (upd (fun _ => 0) 0 1) [0], [1], [[0], [0]]⟩ := rfl
  have r3 := Reach.fork r2 e3
  exact ⟨_, _, r3, rfl⟩

end Formal.Thought.Kv
