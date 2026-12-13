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
knows after the ranges below `j`.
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

end NonosExtraction.IovaHoles
