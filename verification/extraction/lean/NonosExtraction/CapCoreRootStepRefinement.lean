/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Emptying a slot whose capability has no parent keeps the index well-formed
(`idxOk_put_none_root`), on the extracted code of `src/capabilities/core`: the
slot is in no child list and its entry has no neighbours, so `unlink` changes
nothing and only the capability goes.
-/

import NonosExtraction.CapCoreReparentPassRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem idxOk_put_none_root {t : Tables} (O : IdxOk t) {x : SlotRef} (hc : cell t x ≠ none)
    (hroot : parV t x = none) : IdxOk (putV t x none) := by
  obtain ⟨hn, hpv⟩ := O.free x hroot
  have hpar0 : parentV t x = none := by rw [parentV_eq hc (O.addr x hc)]; exact hroot
  have hu : unlinkV t x = setLink t x { lnk t x with next := none, prev := none } := by
    unfold unlinkV; simp only [hn, hpv, hpar0]
  have hlx : ∀ y, lnk (unlinkV t x) y = lnk t y := fun y => by
    rw [hu, lnk_setLink]
    split
    · rename_i h
      have : y = x := (slotref_ext_iff y x).1 h.2
      subst this
      rcases e : lnk t y with ⟨f, nx, pv⟩
      rw [e] at hn hpv; simp at hn hpv; simp [hn, hpv]
    · rfl
  have hl : ∀ y, lnk (putV t x none) y = lnk t y := fun y => by
    rw [putV_none hc, lnk_setSlot, hlx]
  have hcell : ∀ y, cell (putV t x none) y = if y = x then none else cell t y := fun y => by
    rw [cell_putV]; by_cases hy : y = x <;> simp [hy, okB_of_cell hc]
  have hpar : ∀ y, parV (putV t x none) y = parV t y := fun y => by
    unfold parV; rw [hcell]; split
    · rename_i e; subst e; exact hroot.symm
    · rfl
  refine ⟨fun q => ?_, fun y hy => ?_, fun y hy => ?_, fun y hy => ?_⟩
  · obtain ⟨L, hs, hd, hm⟩ := O.inv q
    refine ⟨L, ?_, hd, fun y => by rw [hm, hpar]⟩
    rw [hl]
    exact sibs_frame hs (fun c _ => by rw [hl]; exact ⟨rfl, rfl⟩)
  · rw [hcell] at hy
    split at hy
    · exact absurd rfl hy
    · rw [putV_none hc, addrB_setSlot, addrB_unlinkV]; exact O.addr y hy
  · rw [hpar] at hy; rw [hl]; exact O.free y hy
  · exact O.acyc y (descV_mono (fun a b h => by rwa [← hpar]) hy)

end NonosExtraction.CapCoreView
