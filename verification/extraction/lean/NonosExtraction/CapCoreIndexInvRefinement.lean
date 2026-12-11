/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The derivation index of `src/capabilities/core/links.rs`, stated on the
views: for every slot `p`, following `first` and then `next` from `p` entry
lists exactly the capabilities whose parent is `p`, each once, with every
`prev` pointing back (`IdxInv`). From it, the two facts revoke walk reads:
a `first` entry names a child (`first_child`), and an empty one marks a leaf
(`first_none_leaf`).
-/

import NonosExtraction.CapCoreDerivedRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- `l` is the list followed from `o` through `next`, each entry `prev`
    naming the one before it (`pr` for the first). -/
inductive Sibs (t : Tables) : Option SlotRef → Option SlotRef → List SlotRef → Prop
  | nil (pr : Option SlotRef) : Sibs t none pr []
  | cons {c : SlotRef} {pr : Option SlotRef} {l : List SlotRef} :
      (lnk t c).prev = pr → Sibs t (lnk t c).next (some c) l → Sibs t (some c) pr (c :: l)

/-- The index is the inverse of the parent fields. -/
def IdxInv (t : Tables) : Prop :=
  ∀ p, ∃ l, Sibs t (lnk t p).first none l ∧ l.Nodup ∧ ∀ y, y ∈ l ↔ parV t y = some p

/-- A list depends only on the `next` and `prev` of its own entries. -/
theorem sibs_frame {t u : Tables} {o pr : Option SlotRef} {l : List SlotRef} (h : Sibs t o pr l)
    (hf : ∀ c ∈ l, (lnk u c).next = (lnk t c).next ∧ (lnk u c).prev = (lnk t c).prev) :
    Sibs u o pr l := by
  induction h with
  | nil pr => exact Sibs.nil pr
  | @cons c pr l hp _ ih =>
    have hc := hf c (List.mem_cons_self ..)
    refine Sibs.cons (hc.2.trans hp) ?_
    rw [hc.1]
    exact ih fun d hd => hf d (List.mem_cons_of_mem _ hd)

/-- The list from a start is unique. -/
theorem sibs_unique {t : Tables} {o pr pr' : Option SlotRef} {l l' : List SlotRef}
    (h : Sibs t o pr l) (h' : Sibs t o pr' l') : l = l' := by
  induction h generalizing pr' l' with
  | nil => cases h'; rfl
  | cons _ _ ih => cases h' with | cons _ h2 => rw [ih h2]

/-- **A `first` entry names a child.** -/
theorem first_child {t : Tables} (I : IdxInv t) {p c : SlotRef} (h : (lnk t p).first = some c) :
    parV t c = some p := by
  obtain ⟨l, hs, -, hm⟩ := I p
  rw [h] at hs
  cases hs
  exact (hm c).1 (List.mem_cons_self ..)

/-- **An empty `first` entry marks a leaf.** -/
theorem first_none_leaf {t : Tables} (I : IdxInv t) {p : SlotRef} (h : (lnk t p).first = none)
    (y : SlotRef) : parV t y ≠ some p := by
  obtain ⟨l, hs, -, hm⟩ := I p
  rw [h] at hs
  cases hs
  exact fun hy => by simpa using (hm y).2 hy

/-- A `next` entry names a sibling: a capability with the same parent. -/
theorem sibs_next {t : Tables} {o pr : Option SlotRef} {l : List SlotRef} (h : Sibs t o pr l)
    {c n : SlotRef} (hc : c ∈ l) (hn : (lnk t c).next = some n) : n ∈ l := by
  induction h with
  | nil => cases hc
  | @cons d pr l _ hs ih =>
    rcases List.mem_cons.mp hc with rfl | hc
    · rw [hn] at hs; cases hs; exact List.mem_cons_of_mem _ (List.mem_cons_self ..)
    · exact List.mem_cons_of_mem _ (ih hc)

end NonosExtraction.CapCoreView
