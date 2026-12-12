/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**The grant check in src/thought/grant/check.rs is the model (M-3, F-15).**
The extracted `check` allows a request exactly when
`Formal.Thought.Grant.check` does for the same grants and request
(`check_refines`), so check_narrow and reach_check hold of the Rust itself:
a fork, or text a thought was given, never gains a label, a tool or the
network its parent lacked.

It rests on the hypothesis `BinarySearchFinds`, stated as in
GrantRecallRefinement: the library `binary_search`, on a slice sorted with no
repeats, returns `Ok` exactly for a member.
-/

import NonosExtraction.ModThoughtGrantCheck.Funs
import Formal.Thought.Grant

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_thought_grant_check

set_option linter.hashCommand false

namespace NonosExtraction.GrantCheck

/-- The grants as the model sees them. -/
def absG (g : thought.grant.types.Grants) : Formal.Thought.Grant.Grants :=
  ⟨g.labels.val.map (·.val), g.tools.val, g.network⟩

/-- The request as the model sees it. -/
def absR : thought.grant.types.Request → Formal.Thought.Grant.Request
  | .Open l => .openL l.val
  | .Recall l => .recall l.val
  | .Tool t => .tool t.val
  | .Network => .network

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

/-- check.rs allows exactly what the model allows, and refuses with the
    request it was given. -/
theorem check_refines (hbs : BinarySearchFinds) (g : thought.grant.types.Grants)
    (hg : Formal.Thought.Grant.Incr (absG g).labels) (r : thought.grant.types.Request) :
    thought.grant.check.check g r ⦃ res =>
      (res = .Ok () ↔ Formal.Thought.Grant.check (absG g) (absR r) = true) ∧
      (res = .Ok () ∨ res = .Err r) ⦄ := by
  have hc := covers_refines hbs g hg
  match r with
  | .Open l | .Recall l | .Network =>
    unfold thought.grant.check.check
    step*
    all_goals simp_all [absR, absG, Formal.Thought.Grant.check]
  | .Tool t =>
    unfold thought.grant.check.check
    by_cases ht : t < 64#u8
    · simp only [ht, if_true]
      step as ⟨y, hy, hy2⟩
      step as ⟨x, hx1, hx2⟩
      have hx : x.val = (g.tools.val >>> t.val) % 2 := by
        rw [hx1, UScalar.val_and, hy, show (1#u64).val = 1 from rfl, Nat.and_one_is_mod]
      have he : (x = 1#u64) ↔ x.val = 1 := by
        constructor
        · rintro rfl; rfl
        · intro h; exact UScalar.eq_of_val_eq (by simp [h])
      have ht' : t.val < 64 := by scalar_tac
      have key : (g.tools.val >>> t.val) % 2 = 1 ↔ g.tools.val.testBit t.val = true := by
        rw [Nat.mod_two_eq_one_iff_testBit_zero, Nat.testBit_shiftRight, Nat.add_zero]
      split <;> simp_all [absR, absG, Formal.Thought.Grant.check]
    · have ht' : ¬ t.val < 64 := by scalar_tac
      simp only [ht, if_false]
      simp_all [absR, absG, Formal.Thought.Grant.check]

#print axioms check_refines

end NonosExtraction.GrantCheck
