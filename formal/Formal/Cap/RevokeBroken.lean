/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What a revoke that ends in `IndexBroken` may leave. The walk of the kernel clears
slots one at a time and checks each against the parent fields before it
clears it; if the derivation index is wrong even after a rebuild, the walk
stops. On IndexBroken, a subset of `a` derivations may be cleared; none
outside them (`RevokePartial`). A refused revoke only ever removes rights:
every capability is as it was or empty, and empty only if it was derived
from `a`. The full revoke is one such outcome (`revokeExec_partial`), and so
is doing nothing (`revokePartial_refl`).
-/

import Formal.Cap.RevokeLeaf

namespace Formal.Cap

open St

/-- `t` is `s` with some of `a` derivations emptied, and nothing else
    changed. -/
def RevokePartial (s : St) (a : Slot) (t : St) : Prop :=
  ∀ y, t.lookup y = s.lookup y ∨ (t.lookup y = none ∧ Desc s y a)

theorem revokePartial_refl (s : St) (a : Slot) : RevokePartial s a s := fun _ => Or.inl rfl

/-- **The full revoke is a partial one.** -/
theorem revokeExec_partial {P : Plat} {s : St} (I : Inv P s) (a : Slot) :
    RevokePartial s a (revokeExec s a) := by
  intro y
  rw [lookup_revokeExec]
  split
  · rename_i h
    exact Or.inr ⟨rfl, (isDesc_iff I y a).1 h⟩
  · exact Or.inl rfl

/-- Clearing one of `a` derivations after a partial revoke is a partial
    revoke. -/
theorem revokePartial_clear1 {s t : St} {a x : Slot} (h : RevokePartial s a t)
    (hx : Desc s x a) : RevokePartial s a (clear1 t x) := by
  intro y
  rw [lookup_clear1]
  split
  · rename_i hy; subst hy; exact Or.inr ⟨rfl, hx⟩
  · exact h y

/-- **No rights appear.** After a partial revoke every capability held was
    held before, unchanged. -/
theorem revokePartial_lookup {s t : St} {a : Slot} (h : RevokePartial s a t) {y : Slot} {k : Cap}
    (hk : t.lookup y = some k) : s.lookup y = some k := by
  rcases h y with he | ⟨hn, -⟩
  · rw [← he]; exact hk
  · rw [hn] at hk; cases hk

end Formal.Cap
