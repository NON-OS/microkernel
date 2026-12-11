/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What the writers of `src/capabilities/core/slot.rs` and `links.rs` leave
alone: a slot write keeps the index, an index write keeps which entries are
addressable and what `parent_of` reads, and an occupied slot is a valid
handle. `put` of an empty value at an occupied slot is the unlink followed by
the slot write (`putV_none`).
-/

import NonosExtraction.CapCorePutRefinement
import NonosExtraction.CapCoreDerivedRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem lnk_setSlot (t : Tables) (s : SlotRef) (v : Option Cap) (x : SlotRef) :
    lnk (setSlot t s v) x = lnk t x := by
  unfold setSlot
  cases e : t.val[s.pid.val]? with
  | none => rfl
  | some T =>
    have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
    simp only
    unfold lnk
    by_cases hq : x.pid.val = s.pid.val
    · rw [hq, e]; simp [Slice.set_val_eq, List.getElem?_set_self hl]
    · simp [Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hq)]

theorem addrB_setLink (t : Tables) (s : SlotRef) (l : Link) (x : SlotRef) :
    addrB (setLink t s l) x = addrB t x := by
  unfold setLink
  cases e : t.val[s.pid.val]? with
  | none => rfl
  | some T =>
    simp only
    split
    · have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
      unfold addrB
      by_cases hq : x.pid.val = s.pid.val
      · rw [hq, e]; simp [Slice.set_val_eq, List.getElem?_set_self hl]
      · simp [Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hq)]
    · rfl

theorem lnk_of_not_addr {t : Tables} {x : SlotRef} (h : addrB t x = false) :
    lnk t x = capabilities.core.links.Link.NONE := by
  unfold lnk; unfold addrB at h
  cases e : t.val[x.pid.val]? with
  | none => rfl
  | some T =>
    rw [e] at h
    simp only at h ⊢
    split
    · rename_i hlv
      have : ¬ x.handle.val < T.links.length := by simpa [hlv] using h
      rw [List.getElem?_eq_none (by simp at this ⊢; omega)]; rfl
    · rfl

theorem okB_of_cell {t : Tables} {x : SlotRef} (h : cell t x ≠ none) : okB t x.pid x.handle = true := by
  unfold cell at h; unfold okB
  cases e : t.val[x.pid.val]? with
  | none => rw [e] at h; exact absurd rfl h
  | some T =>
    rw [e] at h
    simp only at h ⊢
    split at h
    · rename_i hv
      have : x.handle.val < T.slots.length := by
        by_contra hn; rw [List.getElem?_eq_none (by simp at hn ⊢; omega)] at h; exact h rfl
      simp [hv.1, hv.2, this]
    · exact absurd rfl h

theorem parentV_eq {t : Tables} {x : SlotRef} (hc : cell t x ≠ none) (ha : addrB t x = true) :
    parentV t x = parV t x := by
  unfold parentV parV cell
  unfold cell at hc
  cases e : t.val[x.pid.val]? with
  | none => rfl
  | some T =>
    rw [e] at hc
    simp only at hc ⊢
    split at hc
    · rename_i hv; simp [ha, hv.1, hv.2]
    · exact absurd rfl hc

theorem parentV_setLink (t : Tables) (s : SlotRef) (l : Link) (x : SlotRef) :
    parentV (setLink t s l) x = parentV t x := by
  unfold setLink
  cases e : t.val[s.pid.val]? with
  | none => rfl
  | some T =>
    simp only
    split
    · have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
      have ha := addrB_setLink t s l x
      unfold setLink at ha; rw [e] at ha; simp only [*, if_true] at ha
      unfold parentV
      rw [ha]
      by_cases hq : x.pid.val = s.pid.val
      · rw [hq, e]; simp [Slice.set_val_eq, List.getElem?_set_self hl]
      · simp [Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hq)]
    · rfl

/-- `put` of nothing at an occupied slot: unlink, then empty the slot. -/
theorem putV_none {t : Tables} {x : SlotRef} (hc : cell t x ≠ none) :
    putV t x none = setSlot (unlinkV t x) x none := by
  unfold putV
  rw [if_pos (okB_of_cell hc)]
  simp [Option.isSome_iff_ne_none.mpr hc]

end NonosExtraction.CapCoreView
