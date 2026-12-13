/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A firmware table the broker admits is whole and checksummed (ACPI
5.2.6)**, on the extracted `verify` of
`src/hardware/broker/acpi/table_check.rs`. `fold_sum`: the byte fold of
`verify` is the sum of the bytes modulo 256. `verify_spec`: when `verify`
answers `Ok`, the header of the bytes passes `declared_length_spec` with
the length of the bytes as its declared length, and, unless the
signature is `FACS`, the bytes sum to zero modulo 256.
-/

import NonosExtraction.AcpiTableCheckRefinement

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_acpi_table_check

set_option linter.hashCommand false

namespace NonosExtraction.AcpiTableCheck

theorem fold_sum (c : hardware.broker.acpi.table_check.verify.closure) :
    ∀ (l : List Std.U8) (acc : Std.U8), ∃ r, NonosExtraction.Std.iterFold
      hardware.broker.acpi.table_check.verify.closure.Insts.CoreOpsFunctionFnMutPairU8SharedU8U8
      l acc c = ok r ∧ r.val = (acc.val + (l.map (·.val)).sum) % 256
  | [], acc => ⟨acc, rfl, by simp⟩
  | x :: xs, acc => by
    obtain ⟨r, hr, hv⟩ := fold_sum c xs (core.num.U8.wrapping_add acc x)
    refine ⟨r, ?_, ?_⟩
    · simp only [NonosExtraction.Std.iterFold,
        hardware.broker.acpi.table_check.verify.closure.Insts.CoreOpsFunctionFnMutPairU8SharedU8U8.call_mut,
        lift, bind_tc_ok]
      exact hr
    · have hs : UScalar.size UScalarTy.U8 = 256 := by simp only [UScalar.size]; scalar_tac
      rw [hv, core.num.U8.wrapping_add_val_eq, hs]
      simp only [List.map_cons, List.sum_cons]; omega

theorem verify_spec (bytes : Slice Std.U8) (sig : Array Std.U8 4#usize) :
    hardware.broker.acpi.table_check.verify bytes sig ⦃ r => r = .Ok () →
      8 ≤ bytes.length ∧ bytes.val.take 4 = sig.val ∧
      (if sig.val = FACS then 8 else 36) ≤ bytes.length ∧ bytes.length ≤ 4194304 ∧
      (sig.val ≠ FACS → (bytes.val.map (·.val)).sum % 256 = 0) ⦄ := by
  unfold hardware.broker.acpi.table_check.verify
  obtain ⟨r, hr, hpost⟩ := WP.spec_imp_exists (declared_length_spec bytes sig)
  rw [hr]; simp only [bind_tc_ok]
  cases r with
  | Err e =>
    simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual]
  | Ok len =>
    obtain ⟨h8, hsig, hmin, hmax⟩ := hpost len rfl
    simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok]
    split
    · exact (WP.spec_ok _).mpr (by intro h; cases h)
    · rename_i hl
      have hlen : len.val = bytes.length := by simpa using hl
      have hF : ∀ p, (Array.make 4#usize [70#u8, 65#u8, 67#u8, 83#u8] p).val = FACS := fun _ => rfl
      simp only [core.array.equality.PartialEqArray.ne, NonosExtraction.BoundLabelRefinement.array_eq_array,
        hF, bind_tc_ok, core.slice.Slice.iter,
        core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.fold, List.drop_zero]
      obtain ⟨t, ht, htv⟩ := fold_sum () bytes.val 0#u8
      rw [hlen] at hmin hmax
      split
      · rename_i hne
        simp only [ht, bind_tc_ok]
        split
        · exact (WP.spec_ok _).mpr (by intro h; cases h)
        · rename_i hz
          refine (WP.spec_ok _).mpr fun _ => ⟨h8, hsig, hmin, hmax, fun _ => ?_⟩
          have hz' : t.val = 0 := by simpa using hz
          rw [hz'] at htv; simpa using htv.symm
      · rename_i hfacs
        refine (WP.spec_ok _).mpr fun _ => ⟨h8, hsig, hmin, hmax, fun hn => ?_⟩
        simp at hfacs; exact absurd hfacs hn

#print axioms fold_sum
#print axioms verify_spec

end NonosExtraction.AcpiTableCheck
