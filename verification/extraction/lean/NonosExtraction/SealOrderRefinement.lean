/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


**A kept release roots list is only replaced by a newer one (seal_order.rs).**
`replaces_spec`: the extracted `replaces` says yes exactly when no list is
kept or the offered generation is above the kept one. `kept_never_older`:
over any sequence of offered lists, each kept when `replaces` says so, the
kept generation never goes down, and a list offered after a newer one was
kept is never put back. So two seals racing leave the newer table kept,
whichever finishes last, as seal_order.rs states. That `snapshot` reads
the roots and the generation together under the table lock is not proved
here: its `filter` iterator and the atomic counter have no Aeneas model.
-/

import NonosExtraction.ModSecurityDevRootsSealOrder.Funs

open Aeneas Aeneas.Std Result
open nonos_m_security_dev_roots_seal_order

set_option linter.hashCommand false

namespace NonosExtraction.SealOrder

theorem replaces_spec (kept : Option Std.U64) (offered : Std.U64) :
    security.dev_roots.seal_order.replaces kept offered =
      ok (match kept with | none => true | some g => decide (g.val < offered.val)) := by
  unfold security.dev_roots.seal_order.replaces
  cases kept <;> simp [core.option.Option.map_or,
    security.dev_roots.seal_order.replaces.closure.Insts.CoreOpsFunctionFnOnceTupleU64Bool.call_once]

/-- A list no newer than the one kept is never kept in its place. -/
theorem older_never_replaces (g offered : Std.U64) (h : offered.val ≤ g.val) :
    security.dev_roots.seal_order.replaces (some g) offered = ok false := by
  rw [replaces_spec]; simp; omega

/-- What is kept after a list is offered: the offered one when `replaces` says so. -/
def keep (kept : Option Std.U64) (offered : Std.U64) : Option Std.U64 :=
  match security.dev_roots.seal_order.replaces kept offered with
  | ok true => some offered
  | _ => kept

/-- The generation kept after a sequence of offered lists, in the order they finish. -/
def keepAll (kept : Option Std.U64) (offers : List Std.U64) : Option Std.U64 :=
  offers.foldl keep kept

theorem keep_mono (kept : Option Std.U64) (offered g : Std.U64) (h : kept = some g) :
    ∃ g', keep kept offered = some g' ∧ g.val ≤ g'.val := by
  subst h
  unfold keep; rw [replaces_spec]
  by_cases e : g.val < offered.val
  · exact ⟨offered, by simp [e], by omega⟩
  · exact ⟨g, by simp [e], le_refl _⟩

/-- Over any order of finishing, the kept generation never goes down. -/
theorem kept_never_older : ∀ (offers : List Std.U64) (kept : Option Std.U64) (g : Std.U64),
    kept = some g → ∃ g', keepAll kept offers = some g' ∧ g.val ≤ g'.val
  | [], _, g, h => ⟨g, by simp [keepAll, h], le_refl _⟩
  | o :: os, kept, g, h => by
    obtain ⟨g1, h1, l1⟩ := keep_mono kept o g h
    obtain ⟨g2, h2, l2⟩ := kept_never_older os _ g1 h1
    exact ⟨g2, by simpa [keepAll] using h2, by omega⟩

#print axioms replaces_spec
#print axioms older_never_replaces
#print axioms kept_never_older

end NonosExtraction.SealOrder
