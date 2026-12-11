/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

A child list of the derivation index read by position (`sibs_iff`), and the
list surgery `links::unlink` performs: taking entry `k` out, with the entry
before it pointed past it and the entry after it pointed back past it, leaves
the list without entry `k` (`sibs_erase`).
-/

import NonosExtraction.CapCoreIndexInvRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The list `l` read by position: its head is `o`, each entry `next` is
    the entry after it, and each entry `prev` the entry before it (`pr`
    for the first). -/
def SibsAt (t : Tables) (o pr : Option SlotRef) (l : List SlotRef) : Prop :=
  o = l.head? ∧ ∀ i (h : i < l.length),
    (lnk t l[i]).next = l[i + 1]? ∧ (lnk t l[i]).prev = (if i = 0 then pr else l[i - 1]?)

theorem sibs_iff (t : Tables) (o pr : Option SlotRef) (l : List SlotRef) :
    Sibs t o pr l ↔ SibsAt t o pr l := by
  induction l generalizing o pr with
  | nil =>
    constructor
    · intro h; cases h; exact ⟨rfl, fun i h => absurd h (by simp)⟩
    · rintro ⟨h, -⟩; simp at h; subst h; exact Sibs.nil pr
  | cons c l ih =>
    constructor
    · intro h
      cases h with
      | cons hp hs =>
        obtain ⟨hh, hi⟩ := (ih _ _).1 hs
        refine ⟨rfl, fun i hl => ?_⟩
        cases i with
        | zero => exact ⟨by simpa [List.head?_eq_getElem?] using hh, by simpa using hp⟩
        | succ j =>
          have := hi j (by simpa using hl)
          refine ⟨by simpa using this.1, ?_⟩
          simp only [List.getElem_cons_succ]
          rw [this.2]
          cases j <;> simp
    · rintro ⟨hh, hi⟩
      simp at hh; subst hh
      have h0 := hi 0 (by simp)
      refine Sibs.cons (by simpa using h0.2) ((ih _ _).2 ⟨by simpa [List.head?_eq_getElem?] using h0.1, fun j hj => ?_⟩)
      have := hi (j + 1) (by simp; omega)
      simp only [List.getElem_cons_succ] at this
      refine ⟨by simpa using this.1, ?_⟩
      rw [this.2]
      cases j <;> simp

/-- **Taking entry `k` out of a list.** If the entry before `k` now points
    past it and the entry after it points back past it, and no other entry
    links changed, the list read from the same start (or from `k` successor
    when `k` was the head) is the list without entry `k`. -/
theorem sibsAt_erase {t u : Tables} {o : Option SlotRef} {l : List SlotRef} {k : Nat}
    (hk : k < l.length) (hs : SibsAt t o none l)
    (hu : ∀ i (h : i < l.length), i ≠ k →
      (lnk u l[i]).next = (if i + 1 = k then l[k + 1]? else (lnk t l[i]).next) ∧
      (lnk u l[i]).prev = (if i = k + 1 then (if k = 0 then none else l[k - 1]?)
        else (lnk t l[i]).prev)) :
    SibsAt u (if k = 0 then l[1]? else o) none (l.eraseIdx k) := by
  obtain ⟨ho, hi⟩ := hs
  have hlen : (l.eraseIdx k).length = l.length - 1 := by simp [List.length_eraseIdx, hk]
  refine ⟨?_, fun i hil => ?_⟩
  · rw [List.head?_eq_getElem?, List.getElem?_eraseIdx]
    split
    · rename_i h0; subst h0; simp
    · rename_i h0
      rw [ho, List.head?_eq_getElem?, if_pos (by omega)]
  · rw [hlen] at hil
    by_cases hik : i < k
    · rw [List.getElem_eraseIdx_of_lt _ hik]
      have h1 := hu i (by omega) (by omega)
      have h2 := hi i (by omega)
      refine ⟨?_, ?_⟩
      · rw [h1.1]
        split
        · rename_i he; rw [List.getElem?_eraseIdx_of_ge (by omega)]; congr 1; omega
        · rw [h2.1, List.getElem?_eraseIdx_of_lt (by omega)]
      · rw [h1.2, if_neg (by omega), h2.2]
        split
        · rfl
        · rw [List.getElem?_eraseIdx_of_lt (by omega)]
    · rw [List.getElem_eraseIdx_of_ge _ (by omega)]
      have h1 := hu (i + 1) (by omega) (by omega)
      have h2 := hi (i + 1) (by omega)
      refine ⟨?_, ?_⟩
      · rw [h1.1, if_neg (by omega), h2.1, List.getElem?_eraseIdx_of_ge (by omega)]
      · rw [h1.2]
        split
        · rename_i he
          have hik' : i = k := by omega
          subst hik'
          split
          · simp
          · rw [List.getElem?_eraseIdx_of_lt (by omega)]
        · rw [h2.2, if_neg (by omega), if_neg (by omega), List.getElem?_eraseIdx_of_ge (by omega)]
          congr 1; omega

end NonosExtraction.CapCoreView
