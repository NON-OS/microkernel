/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Taking a hole keeps the holes apart**, on the extracted `take_hole` of
`src/hardware/broker/confine/iova_holes.rs`. `take_hole_apart_spec`: when
the holes are apart and end below `next`, they are apart and end below
`next` after any call.
-/

import NonosExtraction.IovaTakeHoleRefinement
import NonosExtraction.RunApartListRefinement
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_holes
namespace NonosExtraction.IovaHoles

theorem take_hole_apart_spec (holes : alloc.vec.Vec (Std.U64 × Std.U64)) (length next : Std.U64)
    (hA : Apart holes.val) (hbelow : ∀ h ∈ holes.val, h.2.val < next.val) :
    hardware.broker.confine.iova_holes.take_hole holes length ⦃ r =>
      Apart r.2.val ∧ ∀ h ∈ r.2.val, h.2.val < next.val ⦄ := by
  apply WP.spec_mono (take_hole_spec holes length fun h hh => Nat.le_of_lt (hA.1 h hh))
  rintro ⟨o, h'⟩ hr
  cases o with
  | none => obtain ⟨rfl, -⟩ := hr; exact ⟨hA, hbelow⟩
  | some a =>
    obtain ⟨i, e, hg, -, hfit, -, -, hres⟩ := hr
    dsimp only at hres ⊢
    have hmem : (a, e) ∈ holes.val := List.mem_of_getElem? hg
    split_ifs at hres with hae
    · rw [hres]
      exact ⟨apart_eraseIdx _ _ hA, fun h hh => hbelow h (List.mem_of_mem_eraseIdx hh)⟩
    · obtain ⟨s, hs, hf⟩ := hres
      rw [hf]
      refine ⟨apart_set_start _ _ a s e hA hg (by omega) (by omega), fun h hh => ?_⟩
      rcases List.mem_or_eq_of_mem_set hh with hh | rfl
      · exact hbelow h hh
      · exact hbelow (a, e) hmem

#print axioms take_hole_apart_spec

end NonosExtraction.IovaHoles
