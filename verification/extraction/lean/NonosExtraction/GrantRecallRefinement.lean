/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**The recall filter in src/thought/grant/recall.rs is the model (M-3, F-15).**
The extracted `recall` returns, for any grants and labels, the kept indices
and the refused count `Formal.Thought.Grant.recall` gives for the same values
(`recall_refines`), so recall_kept, recall_narrow and recall_reach hold of the
Rust itself.

It rests on one named hypothesis, `BinarySearchFinds`: the library
`binary_search`, on a slice sorted with no repeats, returns `Ok` exactly for a
member. Aeneas has no model of it, so the extraction declares it opaque.
The labels are sorted with no repeats because `Grants::new` sorts and
dedups them (narrow.rs).
-/

import NonosExtraction.ModThoughtGrantRecall.Funs
import Formal.Thought.Recall

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_grant_recall

set_option linter.hashCommand false

namespace NonosExtraction.GrantRecall

/-- The grants as the model sees them. -/
def absG (g : thought.grant.types.Grants) : Formal.Thought.Grant.Grants :=
  ⟨g.labels.val.map (·.val), g.tools.val, g.network⟩

/-- What the Rust library documents of `binary_search` on a sorted slice. -/
def BinarySearchFinds : Prop :=
  ∀ (s : Slice Std.U64) (x : Std.U64), Formal.Thought.Grant.Incr (s.val.map (·.val)) →
    core.slice.Slice.binary_search core.cmp.OrdU64 s x
      ⦃ r => r.ok? = decide (x.val ∈ s.val.map (·.val)) ⦄

theorem covers_refines (hbs : BinarySearchFinds) (g : thought.grant.types.Grants)
    (hg : Formal.Thought.Grant.Incr (absG g).labels) (l : Std.U64) :
    thought.grant.types.Grants.covers g l
      ⦃ b => b = Formal.Thought.Grant.covers (absG g) l.val ⦄ := by
  unfold thought.grant.types.Grants.covers
  obtain ⟨r, hr, hp⟩ := WP.spec_imp_exists (hbs (alloc.vec.Vec.deref g.labels) l hg)
  simp only [hr, bind_tc_ok]
  cases r <;> simp_all [core.result.Result.is_ok, alloc.vec.Vec.deref, absG,
    Formal.Thought.Grant.covers]

/-- The labels as numbers. -/
abbrev nums (labels : Slice Std.U64) : List Nat := labels.val.map (·.val)

/-- After `k` labels: what is kept and refused, then what the model does with
    the rest, is what the model does with all of them. -/
def Inv (G : Formal.Thought.Grant.Grants) (labels : Slice Std.U64)
    (x : alloc.vec.Vec Std.Usize × Std.Usize × Std.Usize) : Prop :=
  x.2.2.val ≤ labels.length ∧ x.1.length + x.2.1.val = x.2.2.val ∧
  x.1.val.map (·.val) ++ (Formal.Thought.Grant.recallK G ((nums labels).drop x.2.2.val) x.2.2.val).1 =
    (Formal.Thought.Grant.recall G (nums labels)).1 ∧
  x.2.1.val + (Formal.Thought.Grant.recallK G ((nums labels).drop x.2.2.val) x.2.2.val).2 =
    (Formal.Thought.Grant.recall G (nums labels)).2

theorem recall_loop_refines (hbs : BinarySearchFinds) (g : thought.grant.types.Grants)
    (hg : Formal.Thought.Grant.Incr (absG g).labels) (labels : Slice Std.U64)
    (x : alloc.vec.Vec Std.Usize × Std.Usize × Std.Usize) (hx : Inv (absG g) labels x) :
    thought.grant.recall.recall_loop g labels x.1 x.2.1 x.2.2 ⦃ r =>
      r.1.val.map (·.val) = (Formal.Thought.Grant.recall (absG g) (nums labels)).1 ∧
      r.2.val = (Formal.Thought.Grant.recall (absG g) (nums labels)).2 ⦄ := by
  unfold thought.grant.recall.recall_loop
  apply loop.spec_decr_nat (measure := fun y => labels.length + 1 - y.2.2.val)
    (inv := Inv (absG g) labels)
  · rintro ⟨kept, refused, k⟩ ⟨h1, h2, h3, h4⟩
    have hc := covers_refines hbs g hg
    unfold thought.grant.recall.recall_loop.body
    dsimp only at h1 h2 h3 h4
    step*
    · have hd : (nums labels).drop k.val = i2.val :: (nums labels).drop (k.val + 1) := by
        rw [List.drop_eq_getElem_cons (by simp [nums]; scalar_tac), i2_post]
        simp [nums]
      rw [hd] at h3 h4
      simp only [Formal.Thought.Grant.recallK, ← b_post] at h3 h4
      by_cases hb : b = true
      · simp only [hb, if_true] at h3 h4 ⊢
        step*
        refine ⟨⟨by scalar_tac, ?_, ?_, ?_⟩, by scalar_tac⟩
        · simp only [alloc.vec.Vec.length] at h2 ⊢; simp [x_post, i3_post]; omega
        · simpa [x_post, i3_post] using h3
        · simpa [i3_post] using h4
      · simp only [hb, if_false, Bool.false_eq_true] at h3 h4 ⊢
        step*
        refine ⟨⟨by scalar_tac, ?_, ?_, ?_⟩, by scalar_tac⟩
        · simp only [alloc.vec.Vec.length] at h2 ⊢; simp [x_post, i3_post]; omega
        · simpa [i3_post] using h3
        · simp only [x_post, i3_post]; omega
    · have hd : (nums labels).drop k.val = [] := List.drop_of_length_le (by simp [nums]; scalar_tac)
      simp only [hd, Formal.Thought.Grant.recallK, List.append_nil, Nat.add_zero] at h3 h4
      exact ⟨h3, h4⟩
  · exact hx

/-- recall.rs returns what the model returns: the kept indices in order and
    the refused count. -/
theorem recall_refines (hbs : BinarySearchFinds) (g : thought.grant.types.Grants)
    (hg : Formal.Thought.Grant.Incr (absG g).labels) (labels : Slice Std.U64) :
    thought.grant.recall.recall g labels ⦃ r =>
      r.kept.val.map (·.val) = (Formal.Thought.Grant.recall (absG g) (nums labels)).1 ∧
      r.refused.val = (Formal.Thought.Grant.recall (absG g) (nums labels)).2 ⦄ := by
  unfold thought.grant.recall.recall
  have hx : Inv (absG g) labels (alloc.vec.Vec.new Std.Usize, 0#usize, 0#usize) := by
    refine ⟨by simp, by simp [alloc.vec.Vec.length], ?_, ?_⟩ <;>
      simp [Formal.Thought.Grant.recall]
  step with recall_loop_refines hbs g hg labels _ hx
  exact ⟨kept_post1, kept_post2⟩

#print axioms recall_refines

end NonosExtraction.GrantRecall
