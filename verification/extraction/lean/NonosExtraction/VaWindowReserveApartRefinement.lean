/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Reserving keeps the window sorted and apart**, on the extracted
`VaWindow::reserve` of `src/hardware/broker/va_window.rs`.
`reserve_apart_spec`: when the free ranges are apart and end below `top`,
they are apart and end below `top` after any call.
-/

import NonosExtraction.VaWindowReserveRefinement
import NonosExtraction.RunApartListRefinement
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_va_window
namespace NonosExtraction.IovaHoles

theorem reserve_apart_spec (w : hardware.broker.va_window.VaWindow) (bytes : Std.U64)
    (hA : Apart w.free.val) (hbelow : ∀ h ∈ w.free.val, h.2.val < w.top.val) :
    w.reserve bytes ⦃ r => Apart r.2.free.val ∧ ∀ h ∈ r.2.free.val, h.2.val < r.2.top.val ⦄ := by
  apply WP.spec_mono (reserve_spec w bytes fun h hh => Nat.le_of_lt (hA.1 h hh))
  rintro ⟨o, w'⟩ hr
  cases o with
  | none => obtain ⟨rfl, -⟩ := hr; exact ⟨hA, hbelow⟩
  | some a =>
    obtain ⟨-, -, -, ⟨i, e, hg, hfit, -, htop, hfree⟩ | ⟨-, ha, htop, -, hfree⟩⟩ := hr
    · dsimp only at htop hfree ⊢
      rw [htop]
      have hmem : (a, e) ∈ w.free.val := List.mem_of_getElem? hg
      split_ifs at hfree with hae
      · rw [hfree]
        exact ⟨apart_eraseIdx _ _ hA, fun h hh => hbelow h (List.mem_of_mem_eraseIdx hh)⟩
      · obtain ⟨s, hs, hf⟩ := hfree
        rw [hf]
        refine ⟨apart_set_start _ _ a s e hA hg (by omega) (by omega), fun h hh => ?_⟩
        rcases List.mem_or_eq_of_mem_set hh with hh | rfl
        · exact hbelow h hh
        · exact hbelow (a, e) hmem
    · dsimp only at htop hfree ⊢
      rw [hfree]
      subst ha
      exact ⟨hA, fun h hh => by have := hbelow h hh; omega⟩

#print axioms reserve_apart_spec

end NonosExtraction.IovaHoles
