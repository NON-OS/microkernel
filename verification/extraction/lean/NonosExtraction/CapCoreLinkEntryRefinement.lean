/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Every index entry after `links::link` (`lnk_linkV`): `x` heads its parent
child list, pointing on to the old head, which points back to `x`; nothing
else changes. Stated for a parent that is addressable and distinct from `x`
and from the old head, as in a well-formed index.
-/

import NonosExtraction.CapCoreUnlinkRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The entry `y` holds after `x` is linked under `p`. -/
def linkedAt (t : Tables) (x p y : SlotRef) : Link :=
  let hd := (lnk t p).first
  if y = x then { first := (lnk t x).first, next := hd, prev := none }
  else if y = p then { lnk t p with first := some x }
  else if some y = hd then { lnk t y with prev := some x }
  else lnk t y

theorem lnk_linkV {t : Tables} {x p : SlotRef} (hpar : parentV t x = some p)
    (hx : addrB t x = true) (hp : addrB t p = true) (hpx : p ≠ x)
    (hh : ∀ h, (lnk t p).first = some h → addrB t h = true ∧ h ≠ x ∧ h ≠ p)
    (y : SlotRef) : lnk (linkV t x) y = linkedAt t x p y := by
  unfold linkV linkedAt
  rw [hpar]
  simp only [hp, if_true]
  rcases ehd : (lnk t p).first with _ | h
  · simp (disch := simp [addrB_setLink, *]) only [lnk_setLink']
    by_cases hy : y = x
    · subst hy; simp [hpx.symm]
    · by_cases hyp : y = p <;> simp_all
  · obtain ⟨hha, hhx, hhp⟩ := hh h ehd
    simp (disch := simp [addrB_setLink, *]) only [lnk_setLink']
    by_cases hy : y = x
    · subst hy; simp [hpx.symm, hhx.symm]
    · by_cases hyp : y = p
      · subst hyp; have := Ne.symm hhp; simp_all
      · by_cases hyh : y = h <;> simp_all

end NonosExtraction.CapCoreView
