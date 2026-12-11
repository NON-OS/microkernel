/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Mask identities, proved bit by bit.** The facts about carrying, masking
and truncating a 32-bit flag word that `Shapes` and `UefiRefinement` state
for every word. Each is proved by extensionality over the 32 bits, with no
`bv_decide`, so none rests on a native-code check.
-/
import Aeneas
set_option linter.hashCommand false

namespace NonosExtraction.Shapes

/-- Carrying a mask survives adding flags, so a caller cannot lose a capability
    by setting an unrelated bit. -/
theorem carrying_survives_more_flags (w m extra : BitVec 32)
    (h : w &&& m = m) : (w ||| extra) &&& m = m := by
  ext i hi
  have := congrArg (fun v => v[i]) h
  simp at this ⊢
  grind

/-- Carrying a union is carrying both halves, which is what makes a compound
    permission test decomposable. -/
theorem carrying_a_union_is_carrying_both (w a b : BitVec 32) :
    ((w &&& (a ||| b)) = (a ||| b)) ↔ ((w &&& a = a) ∧ (w &&& b = b)) := by
  constructor
  · intro h
    constructor <;> (ext i hi; have := congrArg (fun v => v[i]) h; simp at this ⊢; grind)
  · rintro ⟨h1, h2⟩
    ext i hi
    have := congrArg (fun v => v[i]) h1; have := congrArg (fun v => v[i]) h2
    simp_all; grind

/-- Masking to a field keeps nothing outside it, which is the property a
    truncating constructor owes its type. -/
theorem masking_keeps_nothing_outside (w f : BitVec 32) :
    (w &&& f) &&& (~~~f) = 0#32 := by
  ext i hi; simp

end NonosExtraction.Shapes

namespace NonosExtraction.Uefi

/-- Anything the meet produces is contained in both arguments. Stated on the
    bitvectors, for every pair, because this is the property a caller relies on
    when it narrows a set before handing it to the firmware. -/
theorem the_meet_is_contained_in_both (a b : BitVec 32) :
    ((a &&& b) &&& a = a &&& b) ∧ ((a &&& b) &&& b = a &&& b) := by
  constructor <;> (ext i hi; simp <;> grind)

/-- The join contains both, likewise. -/
theorem the_join_contains_both (a b : BitVec 32) :
    ((a ||| b) &&& a = a) ∧ ((a ||| b) &&& b = b) := by
  constructor <;> (ext i hi; simp; grind)

/-- The eight flags fit inside that mask, so truncation is lossless on anything
    the type can legitimately hold. -/
theorem truncation_loses_nothing_defined (w : BitVec 32)
    (h : w &&& 0xFFFFFF00#32 = 0#32) : w &&& 0xFF#32 = w := by
  ext i hi
  have := congrArg (fun v => v[i]) h
  simp only [BitVec.getElem_and, BitVec.getElem_zero] at this ⊢
  have key : ∀ j (hj : j < 32), (255#32)[j] = !(4294967040#32)[j] := by decide
  rw [key i hi]
  cases hw : w[i] <;> simp_all

end NonosExtraction.Uefi

#print axioms NonosExtraction.Shapes.carrying_survives_more_flags
#print axioms NonosExtraction.Shapes.carrying_a_union_is_carrying_both
#print axioms NonosExtraction.Shapes.masking_keeps_nothing_outside
#print axioms NonosExtraction.Uefi.the_meet_is_contained_in_both
#print axioms NonosExtraction.Uefi.the_join_contains_both
#print axioms NonosExtraction.Uefi.truncation_loses_nothing_defined
