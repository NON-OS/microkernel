/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The user DMA window search picks the first free range that fits**,
on the extracted `first_fit` of `src/hardware/broker/va_window.rs`,
with `Wf`, `fitsAt` and `Seen` of `HolesDefRefinement.lean`.
`va_first_fit_spec`: for well-formed ranges and a nonzero request,
`first_fit` never panics and answers the first range that fits, or none
when no range fits.
-/

import NonosExtraction.HolesDefRefinement
import NonosExtraction.ModHardwareBrokerVaWindow.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_va_window

set_option linter.hashCommand false

namespace NonosExtraction.IovaHoles

theorem va_first_fit_spec (free : Slice (Std.U64 × Std.U64)) (bytes : Std.U64)
    (hwf : Wf free.val) (hb : 0 < bytes.val) :
    hardware.broker.va_window.first_fit free bytes ⦃ o => Seen free.val bytes.val free.length o ⦄ := by
  unfold hardware.broker.va_window.first_fit hardware.broker.va_window.first_fit_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Option Std.Usize × Std.Usize) => free.length - st.2.val)
    (inv := fun (st : Option Std.Usize × Std.Usize) => st.2.val ≤ free.length ∧
      Seen free.val bytes.val st.2.val st.1)
  · rintro ⟨found, j⟩ ⟨hj, hs⟩
    simp only at hj hs
    dsimp only
    unfold hardware.broker.va_window.first_fit_loop.body
    step*
    obtain ⟨start, end1⟩ := p
    have hjl : j.val < free.val.length := by scalar_tac
    have hget : free.val[j.val]? = some (start, end1) := by
      rw [List.getElem?_eq_getElem hjl, p_post]
    have hse : start.val ≤ end1.val := hwf _ (List.mem_of_getElem? hget)
    cases found with
    | some i =>
      obtain ⟨hi, hf, hlt⟩ := hs
      simp only [Option.isNone_some, Bool.false_eq_true, if_false, bind_tc_ok]
      step*
      exact ⟨by scalar_tac, ⟨by scalar_tac, hf, hlt⟩, by scalar_tac⟩
    | none =>
      simp only [Option.isNone_none, if_true]
      step*
      split
      · step*
        refine ⟨by scalar_tac, ⟨by scalar_tac, ⟨start, end1, hget, hb, by scalar_tac⟩, hs⟩,
          by scalar_tac⟩
      · step*
        refine ⟨by scalar_tac, fun k hk => ?_, by scalar_tac⟩
        by_cases hkj : k = j.val
        · subst hkj; rintro ⟨s', e', hk', -, hle⟩
          rw [hget] at hk'; cases hk'; scalar_tac
        · exact hs k (by scalar_tac)
  · simp [Seen]

#print axioms va_first_fit_spec

end NonosExtraction.IovaHoles
