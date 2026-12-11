/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The well-formed index (`IdxOk`): the child lists are the inverse of the
parent fields (`IdxInv`), every capability has an index entry, an entry in no
list has no `next` or `prev`, and no capability is derived from itself.
Revoke walk empties one leaf at a time with `put`; this file proves the
facts about one such step that do not depend on the list surgery.
-/

import NonosExtraction.CapCoreUnlinkRefinement
import NonosExtraction.CapCoreSibsRefinement
import NonosExtraction.CapCoreWalkSafeRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

structure IdxOk (t : Tables) : Prop where
  inv : IdxInv t
  addr : ∀ y, cell t y ≠ none → addrB t y = true
  free : ∀ y, parV t y = none → (lnk t y).next = none ∧ (lnk t y).prev = none
  acyc : ∀ y, ¬ DescV t y y

theorem addrB_setSlot (t : Tables) (s : SlotRef) (v : Option Cap) (x : SlotRef) :
    addrB (setSlot t s v) x = addrB t x := by
  unfold setSlot
  cases e : t.val[s.pid.val]? with
  | none => rfl
  | some T =>
    have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
    simp only
    unfold addrB
    by_cases hq : x.pid.val = s.pid.val
    · rw [hq, e]; simp [Slice.set_val_eq, List.getElem?_set_self hl]
    · simp [Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hq)]

theorem addrB_unlinkV (t : Tables) (x y : SlotRef) : addrB (unlinkV t x) y = addrB t y := by
  unfold unlinkV
  simp only [addrB_setLink]
  split <;> split <;> (try split) <;> (try split) <;> simp [addrB_setLink]

theorem nodup_getElem?_eq {l : List SlotRef} (hd : l.Nodup) {i j : Nat} (hi : i < l.length) :
    l[j]? = some l[i] ↔ j = i := by
  constructor
  · intro h
    obtain ⟨hj, he⟩ := List.getElem?_eq_some_iff.mp h
    exact (hd.getElem_inj_iff).1 he
  · rintro rfl; simp

theorem mem_eraseIdx_nodup {l : List SlotRef} (hd : l.Nodup) {k : Nat} (hk : k < l.length)
    (y : SlotRef) : y ∈ l.eraseIdx k ↔ y ≠ l[k] ∧ y ∈ l := by
  rw [← hd.erase_getElem k hk, hd.mem_erase_iff]

/-- A leaf emptied: the capabilities and parents after `put` of nothing. -/
theorem parV_putV_none {t : Tables} {x : SlotRef} (hc : cell t x ≠ none) (y : SlotRef) :
    parV (putV t x none) y = if y = x then none else parV t y := by
  unfold parV
  rw [cell_putV]
  by_cases hy : y = x
  · simp [hy, okB_of_cell hc]
  · simp [hy]

theorem lnk_putV_none {t : Tables} {x : SlotRef} (hc : cell t x ≠ none) (y : SlotRef) :
    lnk (putV t x none) y = lnk (unlinkV t x) y := by
  rw [putV_none hc, lnk_setSlot]

end NonosExtraction.CapCoreView
