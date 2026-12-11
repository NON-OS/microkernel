/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Whether a surface register races a mapping change, on the extracted code of
`src/kernel_core/surface_registry/pin/register_race.rs`.

Under the pin gate, a surface register refuses a range that an mmap or munmap
is changing, so no frame it read can be freed and handed to the next owner
while the surface still shares it. The theorems: `ranges_meet` is
`a < b_end ∧ b < a_end`; it never misses a shared address; and for two nonempty
ranges it is true exactly when they share one. An empty range lying inside the
other also counts as meeting, which only refuses more. It never fails.
-/

import NonosExtraction.PinRegisterRace

open Aeneas Aeneas.Std Result
open nonos_x_pin_register_race

set_option linter.hashCommand false

namespace NonosExtraction.SurfaceRangesMeet

/-- The rule as written. -/
theorem ranges_meet_is_the_rule (a ae b be : Std.U64) :
    register_race.ranges_meet a ae b be = ok (decide (a.val < be.val ∧ b.val < ae.val)) := by
  unfold register_race.ranges_meet
  by_cases h1 : a < be
  · have v1 := (UScalar.lt_equiv a be).1 h1
    simp only [h1, if_true]
    congr 1
    apply decide_eq_decide.2
    rw [UScalar.lt_equiv]
    exact ⟨fun h => ⟨v1, h⟩, fun h => h.2⟩
  · have v1 : ¬ a.val < be.val := fun e => h1 ((UScalar.lt_equiv a be).2 e)
    simp only [h1, if_false]
    congr 1; symm; apply decide_eq_false
    exact fun h => v1 h.1

/-- **No overlap is missed.** If the two ranges share an address, they meet. -/
theorem shared_address_meets (a ae b be : Std.U64) (x : Nat)
    (h : a.val ≤ x ∧ x < ae.val ∧ b.val ≤ x ∧ x < be.val) :
    register_race.ranges_meet a ae b be = ok true := by
  rw [ranges_meet_is_the_rule]
  congr 1; apply decide_eq_true; omega

/-- Two nonempty ranges meet exactly when they share an address. -/
theorem nonempty_meet_iff_shared (a ae b be : Std.U64) (ha : a.val < ae.val) (hb : b.val < be.val) :
    register_race.ranges_meet a ae b be = ok true ↔
      ∃ x, a.val ≤ x ∧ x < ae.val ∧ b.val ≤ x ∧ x < be.val := by
  rw [ranges_meet_is_the_rule]
  constructor
  · intro h
    have h' := of_decide_eq_true (Result.ok.inj h)
    by_cases hab : a.val ≤ b.val
    · exact ⟨b.val, hab, h'.2, le_refl _, hb⟩
    · exact ⟨a.val, le_refl _, ha, by omega, h'.1⟩
  · rintro ⟨x, h1, h2, h3, h4⟩
    congr 1; apply decide_eq_true; omega

#print axioms NonosExtraction.SurfaceRangesMeet.ranges_meet_is_the_rule
#print axioms NonosExtraction.SurfaceRangesMeet.shared_address_meets
#print axioms NonosExtraction.SurfaceRangesMeet.nonempty_meet_iff_shared

end NonosExtraction.SurfaceRangesMeet
