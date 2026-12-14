/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Free ranges as start and end pairs**, shared by the IOVA holes of
`src/hardware/broker/confine/iova_holes.rs` and the user DMA window of
`src/hardware/broker/va_window.rs`. `Wf`: every range starts at or
below its end. `fitsAt l len k`: range `k` exists, `len` is not zero
and fits between its start and end. `Seen`: what a first-fit search
knows after the ranges below `j`. `Cov l a`: address `a` lies in a
range. `cov_concat` and `cov_pop`: the addresses of a list with one
range added at the end, and with its last range taken off.
-/

import Aeneas

open Aeneas Aeneas.Std

namespace NonosExtraction.IovaHoles

/-- Every hole starts at or below its end. -/
def Wf (l : List (Std.U64 × Std.U64)) : Prop := ∀ h ∈ l, h.1.val ≤ h.2.val

/-- Hole `k` exists and `len` (nonzero) fits in it. -/
def fitsAt (l : List (Std.U64 × Std.U64)) (len : Nat) (k : Nat) : Prop :=
  ∃ s e, l[k]? = some (s, e) ∧ 0 < len ∧ s.val + len ≤ e.val

/-- What the search knows after looking at the holes below `j`. -/
def Seen (l : List (Std.U64 × Std.U64)) (len : Nat) (j : Nat) : Option Std.Usize → Prop
  | none => ∀ k < j, ¬ fitsAt l len k
  | some i => i.val < j ∧ fitsAt l len i.val ∧ ∀ k < i.val, ¬ fitsAt l len k

/-- Address `a` lies in one of the holes. -/
def Cov (l : List (Std.U64 × Std.U64)) (a : Nat) : Prop := ∃ h ∈ l, h.1.val ≤ a ∧ a < h.2.val

theorem cov_concat (l : List (Std.U64 × Std.U64)) (x : Std.U64 × Std.U64) (a : Nat) :
    Cov (l ++ [x]) a ↔ Cov l a ∨ (x.1.val ≤ a ∧ a < x.2.val) := by
  simp only [Cov, List.mem_append, List.mem_singleton]
  constructor
  · rintro ⟨h, hm | rfl, hh⟩
    · exact Or.inl ⟨h, hm, hh⟩
    · exact Or.inr hh
  · rintro (⟨h, hm, hh⟩ | hh)
    · exact ⟨h, Or.inl hm, hh⟩
    · exact ⟨x, Or.inr rfl, hh⟩

theorem cov_pop (l : List (Std.U64 × Std.U64)) (s n : Std.U64) (hl : l.getLast? = some (s, n))
    (hsn : s.val ≤ n.val) (a : Nat) :
    (s.val ≤ a ∨ Cov l.dropLast a) ↔ (n.val ≤ a ∨ Cov l a) := by
  have he : l = l.dropLast ++ [(s, n)] := (List.dropLast_append_getLast? _ hl).symm
  conv => rhs; rw [he]
  rw [cov_concat]
  dsimp only
  constructor
  · rintro (h | h)
    · by_cases hn : n.val ≤ a
      · exact Or.inl hn
      · exact Or.inr (Or.inr ⟨h, by omega⟩)
    · exact Or.inr (Or.inl h)
  · rintro (h | h | h)
    · exact Or.inl (by omega)
    · exact Or.inr h
    · exact Or.inl h.1

end NonosExtraction.IovaHoles
