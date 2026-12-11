/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Counting slots for the termination of the revoke. Every occupied slot of the tables has
a position in `Pos t`, a finite set of at most `total t` pairs (`card_pos`).
And three facts about derivation chains: they compose (`descV_trans`), they
can be read from the first link (`descV_first`), and emptying a leaf breaks
none that does not start at it (`descV_clear_leaf`).
-/

import NonosExtraction.CapCoreCountRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- Where a slot sits: its table and handle. -/
def key (y : SlotRef) : Nat × Nat := (y.pid.val, y.handle.val)

theorem key_inj {x y : SlotRef} (h : key x = key y) : x = y := by
  rcases x with ⟨xp, xh⟩; rcases y with ⟨yp, yh⟩
  simp only [key, Prod.mk.injEq] at h
  simp [UScalar.eq_of_val_eq h.1, UScalar.eq_of_val_eq h.2]

/-- The positions of the slots of tables `l`, the first numbered `i`. -/
def posL : List Table → Nat → List (Nat × Nat)
  | [], _ => []
  | T :: ts, i => (List.range T.slots.length).map (fun h => (i, h)) ++ posL ts (i + 1)

theorem posL_length (l : List Table) (i : Nat) :
    (posL l i).length = (l.map (fun T => T.slots.length)).sum := by
  induction l generalizing i with
  | nil => rfl
  | cons T ts ih => simp [posL, ih]

theorem mem_posL (l : List Table) (i p h : Nat) (T : Table) (hT : l[p]? = some T)
    (hh : h < T.slots.length) : (i + p, h) ∈ posL l i := by
  induction l generalizing i p with
  | nil => cases hT
  | cons T' ts ih =>
    cases p with
    | zero => simp at hT; subst hT; simp [posL, hh]
    | succ q =>
      simp only [List.getElem?_cons_succ] at hT
      have := ih (i + 1) q hT
      simp only [posL, List.mem_append]
      right; rw [show i + (q + 1) = i + 1 + q by omega]; exact this

/-- Every slot position of the tables. -/
def Pos (t : Tables) : Finset (Nat × Nat) := (posL t.val 0).toFinset

theorem card_pos (t : Tables) : (Pos t).card ≤ total t := by
  unfold Pos total
  rw [← posL_length t.val 0]
  exact List.toFinset_card_le _

theorem key_mem_pos {t : Tables} {y : SlotRef} (h : cell t y ≠ none) : key y ∈ Pos t := by
  unfold cell at h
  cases e : t.val[y.pid.val]? with
  | none => rw [e] at h; exact absurd rfl h
  | some T =>
    rw [e] at h
    simp only at h
    split at h
    · have hh : y.handle.val < T.slots.length := by
        by_contra hn; rw [List.getElem?_eq_none (by simp at hn ⊢; omega)] at h; exact h rfl
      unfold Pos key
      rw [List.mem_toFinset]
      have := mem_posL t.val 0 y.pid.val y.handle.val T e hh
      simpa using this
    · exact absurd rfl h

theorem descV_trans {t : Tables} {x y z : SlotRef} (h1 : DescV t x y) (h2 : DescV t y z) :
    DescV t x z := by
  induction h2 with
  | child hp => exact DescV.up h1 hp
  | up _ hp ih => exact DescV.up ih hp

/-- A chain read from its first link. -/
theorem descV_first {t : Tables} {x y : SlotRef} (h : DescV t x y) :
    parV t x = some y ∨ ∃ z, parV t x = some z ∧ DescV t z y := by
  induction h with
  | child hp => exact Or.inl hp
  | up hw hp ih =>
    rcases ih with h | ⟨z, hz, hd⟩
    · exact Or.inr ⟨_, h, DescV.child hp⟩
    · exact Or.inr ⟨z, hz, DescV.up hd hp⟩

theorem descV_occupied {t : Tables} {y a : SlotRef} (h : DescV t y a) : cell t y ≠ none := by
  rcases descV_first h with hp | ⟨z, hp, -⟩ <;> exact cell_of_parV hp

/-- Whatever something is derived from has a child. -/
theorem descV_has_child {t : Tables} {x y : SlotRef} (h : DescV t x y) : ∃ c, parV t c = some y := by
  cases h with
  | child hp => exact ⟨_, hp⟩
  | up _ hp => exact ⟨_, hp⟩

/-- **Emptying a leaf breaks no chain that does not start at it.** -/
theorem descV_clear_leaf {t u : Tables} {x : SlotRef}
    (hleaf : ∀ c, parV t c ≠ some x) (hu : ∀ y, y ≠ x → parV u y = parV t y)
    {z y : SlotRef} (hz : z ≠ x) (h : DescV t z y) : DescV u z y := by
  induction h with
  | child hp => exact DescV.child ((hu _ hz).trans hp)
  | up hw hp ih =>
    refine DescV.up ih ((hu _ ?_).trans hp)
    intro e
    obtain ⟨c, hc⟩ := descV_has_child hw
    exact hleaf c (e ▸ hc)

end NonosExtraction.CapCoreView
