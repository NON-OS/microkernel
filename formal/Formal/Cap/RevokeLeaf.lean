/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`cap_revoke` one slot at a time. A derivation index lets the kernel revoke by
walking the tree below the revoked slot and clearing leaves, never scanning
every table. This file is the specification side of that walk:

* clearing a leaf (a slot no capability names as its parent) changes whether
  any other slot is derived from `a` not at all (`desc_clear1_iff`);
* so any walk that clears leaves derived from `a` until none is left ends in
  exactly the table `revokeExec` computes (`leafWalk_lookup`,
  `leafWalk_revokeExec`);
* and in a reachable state such a walk can always go on: the derived slot made
  last is a leaf (`exists_leaf`), since a child is always younger.
-/

import Formal.Cap.Exec

namespace Formal.Cap

open St

/-- No capability names `x` as its parent. -/
def Leaf (s : St) (x : Slot) : Prop := ∀ y k, s.lookup y = some k → k.parent ≠ some x

/-- `x` emptied, nothing else touched. -/
def clear1 (s : St) (x : Slot) : St := s.put x none

theorem lookup_clear1 (s : St) (x y : Slot) :
    (clear1 s x).lookup y = if y = x then none else s.lookup y := by
  unfold clear1
  by_cases hx : s.maskOf x.pid = none
  · by_cases hy : y = x
    · subst hy
      have : s.lookup y = none := by
        unfold lookup; unfold maskOf at hx
        cases h : s.procs y.pid <;> simp_all
      rw [if_pos rfl, ← this]
      unfold lookup put
      cases h : s.procs y.pid <;> simp_all
    · rw [if_neg hy, lookup_put_other s x y none hy]
  · rw [lookup_put s x y none hx]

theorem desc_of_clear1 {s : St} {x y a : Slot} (h : Desc (clear1 s x) y a) : Desc s y a := by
  induction h with
  | child hk hp =>
    rw [lookup_clear1] at hk
    split at hk
    · cases hk
    · exact Desc.child hk hp
  | trans hk hp _ ih =>
    rw [lookup_clear1] at hk
    split at hk
    · cases hk
    · exact Desc.trans hk hp ih

theorem clear1_of_desc {s : St} {x y a : Slot} (hl : Leaf s x) (h : Desc s y a) :
    y ≠ x → Desc (clear1 s x) y a := by
  induction h with
  | child hk hp =>
    intro hy
    exact Desc.child (by rw [lookup_clear1, if_neg hy]; exact hk) hp
  | @trans y z _ k hk hp _ ih =>
    intro hy
    have hz : z ≠ x := fun e => hl _ _ hk (e ▸ hp)
    exact Desc.trans (by rw [lookup_clear1, if_neg hy]; exact hk) hp (ih hz)

/-- **Clearing a leaf moves no other slot in or out of `a` subtree.** -/
theorem desc_clear1_iff {s : St} {x y a : Slot} (hl : Leaf s x) (hy : y ≠ x) :
    Desc (clear1 s x) y a ↔ Desc s y a :=
  ⟨desc_of_clear1, fun h => clear1_of_desc hl h hy⟩

/-- A walk that clears, one at a time, a leaf derived from `a`, until nothing
    derived from `a` is left. -/
inductive LeafWalk (a : Slot) : St → St → Prop
  | done (s : St) : (∀ y, ¬ Desc s y a) → LeafWalk a s s
  | step (s t : St) (x : Slot) : Desc s x a → Leaf s x → LeafWalk a (clear1 s x) t →
      LeafWalk a s t

/-- **Every leaf walk ends in the same table:** what was derived from `a` is
    empty and every other slot is as it was. -/
theorem leafWalk_lookup {a : Slot} {s t : St} (w : LeafWalk a s t) (y : Slot) :
    (Desc s y a → t.lookup y = none) ∧ (¬ Desc s y a → t.lookup y = s.lookup y) := by
  induction w generalizing y with
  | done s h => exact ⟨fun hd => absurd hd (h y), fun _ => rfl⟩
  | step s t x hx hl _ ih =>
    by_cases hy : y = x
    · subst hy
      have hn : ¬ Desc (clear1 s y) y a := fun h => by
        obtain ⟨k, hk⟩ := desc_occupied h
        rw [lookup_clear1, if_pos rfl] at hk; cases hk
      refine ⟨fun _ => ?_, fun h => absurd hx h⟩
      rw [(ih y).2 hn, lookup_clear1, if_pos rfl]
    · refine ⟨fun hd => (ih y).1 ((desc_clear1_iff hl hy).2 hd), fun hd => ?_⟩
      rw [(ih y).2 (fun h => hd ((desc_clear1_iff hl hy).1 h)), lookup_clear1, if_neg hy]

/-- So a leaf walk computes `revokeExec` table. -/
theorem leafWalk_revokeExec {P : Plat} {a : Slot} {s t : St} (I : Inv P s) (w : LeafWalk a s t)
    (y : Slot) : t.lookup y = (revokeExec s a).lookup y := by
  rw [lookup_revokeExec]
  by_cases h : Desc s y a
  · rw [(leafWalk_lookup w y).1 h, if_pos ((isDesc_iff I y a).2 h)]
  · have : isDesc s s.clock y a = false := by
      cases e : isDesc s s.clock y a
      · rfl
      · exact absurd ((isDesc_iff I y a).1 e) h
    rw [(leafWalk_lookup w y).2 h, this]; rfl

/-- **A walk can always go on.** In a state that holds the invariant, if
    anything is derived from `a`, so is a leaf: follow children down; each is
    younger than its parent and older than the clock, so the descent ends. -/
theorem exists_leaf {P : Plat} {s : St} (I : Inv P s) {a x : Slot} (hx : Desc s x a) :
    ∃ z, Desc s z a ∧ Leaf s z := by
  obtain ⟨k, hk⟩ := desc_occupied hx
  suffices H : ∀ n z k, Desc s z a → s.lookup z = some k → s.clock - k.born = n →
      ∃ z, Desc s z a ∧ Leaf s z from H _ x k hx hk rfl
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro z k hz hk hn
    by_cases hl : Leaf s z
    · exact ⟨z, hz, hl⟩
    · unfold Leaf at hl
      obtain ⟨y, k', hk', hp⟩ : ∃ y k', s.lookup y = some k' ∧ k'.parent = some z :=
        Classical.byContradiction fun hne =>
          hl fun y k' hk' hp => hne ⟨y, k', hk', hp⟩
      obtain ⟨k0, hk0, -, -, -, hb⟩ := I.link y k' z hk' hp
      rw [hk] at hk0; cases hk0
      have := I.born y k' hk'
      exact ih (s.clock - k'.born) (by omega) y k' (Desc.trans hk' hp hz) hk' rfl

end Formal.Cap
