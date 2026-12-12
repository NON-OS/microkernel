/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**The grant narrow in src/thought/grant/narrow.rs is the model (M-3, F-15).**
The extracted `narrow` returns the grants `Formal.Thought.Grant.narrow` gives
for the same parent and request (`narrow_refines`): the labels both hold, the
tools both hold, and the network only when both allow it. With
`narrow_incr`, the labels it returns are sorted with no repeats, the premise
`recall_refines` and `check_refines` take.

It rests on two named hypotheses about library calls Aeneas has no model
of, each over input already sorted with no repeats: `sort_unstable` leaves
the slice as it is (`SortKeepsSorted`), and `Vec::dedup` leaves the vector as
it is (`DedupKeepsDistinct`).
-/

import NonosExtraction.GrantNarrowLoopRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_grant_narrow
open Formal.Thought.Grant (Incr)

set_option linter.hashCommand false

namespace NonosExtraction.GrantNarrow

/-- The grants as the model sees them. -/
def absG (g : thought.grant.types.Grants) : Formal.Thought.Grant.Grants :=
  ⟨g.labels.val.map (·.val), g.tools.val, g.network⟩

/-- What the Rust library documents of `sort_unstable`, on sorted input. -/
def SortKeepsSorted : Prop :=
  ∀ s : Slice Std.U64, Incr (nums s.val) →
    core.slice.Slice.sort_unstable core.cmp.OrdU64 s ⦃ s' => s'.val = s.val ⦄

/-- What the Rust library documents of `Vec::dedup`, on input with no repeats. -/
def DedupKeepsDistinct : Prop :=
  ∀ v : alloc.vec.Vec Std.U64, Incr (nums v.val) →
    alloc.vec.Vec.dedup Global core.cmp.PartialEqU64 v ⦃ v' => v'.val = v.val ⦄

/-- narrow.rs returns the grants the model narrows to. -/
theorem narrow_refines (hs : SortKeepsSorted) (hd : DedupKeepsDistinct)
    (p q : thought.grant.types.Grants) (hp : Incr (absG p).labels) (hq : Incr (absG q).labels) :
    thought.grant.narrow.narrow p q ⦃ g =>
      absG g = Formal.Thought.Grant.narrow (absG p) (absG q) ⦄ := by
  unfold thought.grant.narrow.narrow thought.grant.types.Grants.impl.labels
  have hx : Inv (alloc.vec.Vec.deref p.labels) (alloc.vec.Vec.deref q.labels)
      (alloc.vec.Vec.new Std.U64, 0#usize, 0#usize) := by
    refine ⟨by simp, by simp, by simp [alloc.vec.Vec.length], ?_⟩
    simp
  simp only [bind_tc_ok]
  step with narrow_loop_refines _ _ _ hx
  have hm : Incr (nums labels.val) := by
    rw [labels_post]; exact Formal.Thought.Grant.merge_incr _ _ hp hq
  unfold thought.grant.types.Grants.new
  step*
  have hb : (if p.network = true then ok q.network else ok false : Result Bool) =
      ok (p.network && q.network) := by cases p.network <;> rfl
  rw [hb]
  simp only [bind_tc_ok, lift, alloc.vec.Vec.deref_mut]
  step with hs ⟨labels.val, labels.property⟩ hm as ⟨s1, hs1⟩
  step with hd ⟨s1.val, s1.property⟩ (by rw [hs1]; exact hm) as ⟨v, hv⟩
  simp only [absG, Formal.Thought.Grant.narrow, hv, hs1, i_post1, UScalar.val_and]
  congr 1

/-- The labels narrow.rs returns are sorted with no repeats. -/
theorem narrow_incr {p q : thought.grant.types.Grants} {g : thought.grant.types.Grants}
    (e : absG g = Formal.Thought.Grant.narrow (absG p) (absG q))
    (hp : Incr (absG p).labels) (hq : Incr (absG q).labels) : Incr (absG g).labels := by
  rw [e]; exact Formal.Thought.Grant.merge_incr _ _ hp hq

#print axioms narrow_refines
#print axioms narrow_incr

end NonosExtraction.GrantNarrow
