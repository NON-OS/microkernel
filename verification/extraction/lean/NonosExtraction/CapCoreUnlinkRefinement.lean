/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Every index entry after `links::unlink` (`lnk_unlinkV`): `x` entry
loses its `next` and `prev`; the entry before `x` points past it, the entry
after `x` points back past it, and when `x` headed its parent list the
parent `first` moves to `x` successor. Nothing else changes. Stated for
neighbours that are addressable and distinct, as they are in a well-formed
index.
-/

import NonosExtraction.CapCoreFrameRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem slotref_ext_iff (x s : SlotRef) : (x.pid = s.pid ∧ x.handle = s.handle) ↔ x = s := by
  rcases x with ⟨xp, xh⟩; rcases s with ⟨sp, sh⟩; simp

theorem lnk_setLink' {t : Tables} {s : SlotRef} (l : Link) (h : addrB t s = true) (y : SlotRef) :
    lnk (setLink t s l) y = if y = s then l else lnk t y := by
  rw [lnk_setLink]
  by_cases hy : y = s
  · subst hy; simp [h]
  · rw [if_neg (fun h' => hy ((slotref_ext_iff y s).1 h'.2)), if_neg hy]

/-- The entry `y` holds after `x` is unlinked. -/
def unlinkedAt (t : Tables) (x p y : SlotRef) : Link :=
  let nx := (lnk t x).next
  let pv := (lnk t x).prev
  if y = x then { lnk t x with next := none, prev := none }
  else { first := if pv = none ∧ y = p then nx else (lnk t y).first,
         next := if some y = pv then nx else (lnk t y).next,
         prev := if some y = nx then pv else (lnk t y).prev }

theorem lnk_unlinkV {t : Tables} {x p : SlotRef} (hx : addrB t x = true)
    (hn : ∀ n, (lnk t x).next = some n → addrB t n = true ∧ n ≠ x)
    (hpr : ∀ pr, (lnk t x).prev = some pr →
      addrB t pr = true ∧ pr ≠ x ∧ (lnk t x).next ≠ some pr)
    (hP : (lnk t x).prev = none → parentV t x = some p ∧ (lnk t p).first = some x ∧
      addrB t p = true ∧ p ≠ x ∧ (lnk t x).next ≠ some p)
    (y : SlotRef) : lnk (unlinkV t x) y = unlinkedAt t x p y := by
  unfold unlinkV unlinkedAt
  rcases enx : (lnk t x).next with _ | n <;> rcases epv : (lnk t x).prev with _ | pr
  · obtain ⟨hpa, hpf, hpaddr, hpx, -⟩ := hP epv
    simp (disch := simp [addrB_setLink, *]) only [enx, epv, hpa, lnk_setLink', hpf,
      if_true]
    by_cases hy : y = x
    · simp [hy, hpx.symm]
    · by_cases hyp : y = p <;> simp_all
  · obtain ⟨hpra, hprx, -⟩ := hpr pr epv
    simp (disch := simp [addrB_setLink, *]) only [enx, epv, lnk_setLink']
    by_cases hy : y = x
    · simp [hy, hprx.symm]
    · by_cases hyp : y = pr <;> simp_all
  · obtain ⟨hpa, hpf, hpaddr, hpx, hpn⟩ := hP epv
    obtain ⟨hna, hnx⟩ := hn n enx
    have hpn' : p ≠ n := fun h => hpn (by rw [enx, h])
    simp (disch := simp [addrB_setLink, *]) only [enx, epv, parentV_setLink, hpa, lnk_setLink', hpf,
      if_neg hpn', if_true]
    by_cases hy : y = x
    · simp [hy, hnx.symm, hpx.symm]
    · by_cases hyp : y = p <;> by_cases hyn : y = n <;> simp_all
  · obtain ⟨hpra, hprx, hprn⟩ := hpr pr epv
    obtain ⟨hna, hnx⟩ := hn n enx
    have hprn' : pr ≠ n := fun h => hprn (by rw [enx, h])
    simp (disch := simp [addrB_setLink, *]) only [enx, epv, lnk_setLink']
    by_cases hy : y = x
    · simp [hy, hnx.symm, hprx.symm]
    · by_cases hyp : y = pr <;> by_cases hyn : y = n <;> simp_all

end NonosExtraction.CapCoreView
