/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The grants of a thought (F-15, a bounded slice): src/thought/grant (types.rs,
check.rs, narrow.rs). A grant set holds labels, sorted with no repeats, tool
bits and the network flag; `check` allows a request the grants cover;
`narrow` keeps the labels in both sets (a two-pointer merge), the tool bits in
both and the network only when both have it.

- mem_merge (Grant/Merge.lean): the merge of narrow.rs keeps exactly the labels in both;
- merge_incr (Grant/Merge.lean): its output is sorted with no repeats, as `Grants::new` needs;
- check_narrow: a request the narrowed grants allow, each of the two sets
  allows (a fork, or text a thought was given, can only keep or drop);
- reach_covers: over any chain of narrows from a root, every label covered
  is covered by the root.

`covers` is membership: `binary_search` on a sorted slice finds exactly its
members (the Rust standard library, not modelled). `Grants::new` sorts and
drops repeats; membership is all `covers` reads, and the merge output is
already sorted (merge_incr).
-/
import Formal.Thought.Grant.Merge

namespace Formal.Thought.Grant

structure Grants where
  labels : List Nat
  tools : Nat
  network : Bool

def covers (g : Grants) (l : Nat) : Bool := decide (l ∈ g.labels)

inductive Request
  | openL (l : Nat)
  | recall (l : Nat)
  | tool (t : Nat)
  | network

/-- check.rs: a tool past 63 names no bit and is refused. -/
def check (g : Grants) : Request → Bool
  | .openL l | .recall l => covers g l
  | .tool t => decide (t < 64) && (g.tools >>> t) % 2 == 1
  | .network => g.network

def narrow (p a : Grants) : Grants := ⟨merge p.labels a.labels, p.tools &&& a.tools, p.network && a.network⟩

theorem covers_narrow {p a : Grants} (hp : Incr p.labels) (ha : Incr a.labels) (l : Nat) :
    covers (narrow p a) l = (covers p l && covers a l) := by
  simp only [covers, narrow, mem_merge _ _ hp ha l]
  by_cases h1 : l ∈ p.labels <;> by_cases h2 : l ∈ a.labels <;> simp [h1, h2]

theorem check_narrow {p a : Grants} (hp : Incr p.labels) (ha : Incr a.labels) (r : Request)
    (h : check (narrow p a) r = true) : check p r = true ∧ check a r = true := by
  cases r with
  | openL l | recall l =>
    simp only [check, covers_narrow hp ha] at h ⊢
    simpa using h
  | tool t =>
    have key : ∀ n : Nat, (n >>> t % 2 = 1) ↔ n.testBit t = true := by
      intro n
      rw [Nat.mod_two_eq_one_iff_testBit_zero, Nat.testBit_shiftRight, Nat.add_zero]
    simp only [check, narrow, Bool.and_eq_true, decide_eq_true_eq, beq_iff_eq] at h ⊢
    have hb := (key _).mp h.2
    rw [Nat.testBit_and, Bool.and_eq_true] at hb
    exact ⟨⟨h.1, (key _).mpr hb.1⟩, ⟨h.1, (key _).mpr hb.2⟩⟩
  | network =>
    simp only [check, narrow, Bool.and_eq_true] at h ⊢
    exact h

/-- The grants reachable from `root` by forks, each narrowed by any request. -/
inductive Reach (root : Grants) : Grants → Prop
  | root : Reach root root
  | fork {g : Grants} (asked : Grants) : Reach root g → Incr asked.labels → Reach root (narrow g asked)

theorem reach_incr {root g : Grants} (hr : Incr root.labels) (h : Reach root g) : Incr g.labels := by
  induction h with
  | root => exact hr
  | fork asked _ ha ih => exact merge_incr _ _ ih ha

theorem reach_check {root g : Grants} (hr : Incr root.labels) (h : Reach root g) :
    ∀ r, check g r = true → check root r = true := by
  induction h with
  | root => exact fun _ h => h
  | fork asked hg ha ih => exact fun r h => ih r (check_narrow (reach_incr hr hg) ha r h).1

theorem reach_covers {root g : Grants} (hr : Incr root.labels) (h : Reach root g) (l : Nat)
    (c : covers g l = true) : covers root l = true :=
  reach_check hr h (.recall l) c

end Formal.Thought.Grant
