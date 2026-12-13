/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Which firmware tables the broker admits**, on the extracted
`src/hardware/broker/acpi/table_check.rs`. `declared_length_spec`: a
length `declared_length` accepts comes from a header of at least 8 bytes
that starts with the signature asked for, and lies between the minimum
header (8 bytes for `FACS`, 36 otherwise) and 4 MiB (`max_table`). What
`verify` adds is in `AcpiTableVerifyRefinement.lean`.
-/

import NonosExtraction.ModHardwareBrokerAcpiTableCheck.Funs
import NonosExtraction.BoundLabelRefinement

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_acpi_table_check
open NonosExtraction.BoundLabelRefinement (slice_eq_array array_eq_array)

set_option linter.hashCommand false

namespace NonosExtraction.AcpiTableCheck

/-- `FACS`, as the code spells it. -/
def FACS : List Std.U8 := [70#u8, 65#u8, 67#u8, 83#u8]

theorem max_table : hardware.broker.acpi.table_check.MAX_TABLE = ok 4194304#usize := by
  unfold hardware.broker.acpi.table_check.MAX_TABLE
  obtain ⟨m, hm, hv, -⟩ := WP.spec_imp_exists
    (UScalar.ShiftLeft_IScalar_spec (4#usize) (20#i32) (UScalar.size .Usize) (by decide)
      (by simp only [UScalarTy.numBits]; cases System.Platform.numBits_eq <;> simp [*]) rfl)
  rw [hm]; congr 1
  apply UScalar.eq_of_val_eq
  rw [hv, Nat.shiftLeft_eq, Nat.mod_eq_of_lt]
  · rfl
  · simp only [UScalar.size, UScalarTy.numBits]; cases System.Platform.numBits_eq <;> simp [*]

theorem declared_length_spec (head : Slice Std.U8) (sig : Array Std.U8 4#usize) :
    hardware.broker.acpi.table_check.declared_length head sig ⦃ r => ∀ len, r = .Ok len →
      8 ≤ head.length ∧ head.val.take 4 = sig.val ∧
      (if sig.val = FACS then 8 else 36) ≤ len.val ∧ len.val ≤ 4194304 ⦄ := by
  unfold hardware.broker.acpi.table_check.declared_length
  simp only [array_eq_array, bind_tc_ok, max_table]
  have h8 : hardware.broker.acpi.table_check.FACS_HEADER = 8#usize := by
    unfold hardware.broker.acpi.table_check.FACS_HEADER; rfl
  have h36 : hardware.broker.acpi.table_check.HEADER = 36#usize := by
    unfold hardware.broker.acpi.table_check.HEADER; rfl
  have hF : ∀ p, (Array.make 4#usize [70#u8, 65#u8, 67#u8, 83#u8] p).val = FACS := fun _ => rfl
  have hne : ∀ (t : Slice Std.U8), Slice.Insts.CoreCmpPartialEqArray.ne core.cmp.PartialEqU8 t sig =
      ok (!decide (t.val = sig.val)) := by
    intro t; unfold Slice.Insts.CoreCmpPartialEqArray.ne; simp [slice_eq_array]
  simp only [hF, h8, h36, hne]
  split <;> rename_i hsig <;> simp only [bind_tc_ok] <;> split
  all_goals first | (exact (WP.spec_ok _).mpr (by intro _ h; cases h)) | skip
  all_goals rename_i hl
  all_goals step*
  all_goals rintro _ ⟨⟩
  all_goals have hsl : s.val = sig.val := by simpa using ‹¬ (!decide (s.val = sig.val)) = true›
  all_goals refine ⟨by scalar_tac, by rw [← hsl, s_post1]; simp [List.slice], ?_, by scalar_tac⟩
  · simp only [decide_eq_true_eq] at hsig; simp only [hsig, if_true]; scalar_tac
  · simp only [decide_eq_true_eq] at hsig; simp only [hsig, if_false]; scalar_tac

#print axioms max_table
#print axioms declared_length_spec

end NonosExtraction.AcpiTableCheck
