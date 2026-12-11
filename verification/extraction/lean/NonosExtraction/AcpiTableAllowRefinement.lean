/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which ACPI tables the broker lets a capsule read, on the extracted code of
`src/hardware/broker/acpi/table_allow.rs`.

Some ACPI tables name where secrets or device memory live, and others are
the code a capsule needs to drive its hardware. The broker hands a capsule a
table only when `readable` allows its signature. The theorem: a signature is
readable exactly when it is one of DSDT, SSDT, PSDT, FACP, FACS, ECDT, BERT and
HEST, or begins with "OEM"; every other table stays with the kernel.
-/

import NonosExtraction.ModHardwareBrokerAcpiTableAllow.Funs
import NonosExtraction.BoundLabelRefinement

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_acpi_table_allow

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction.AcpiTableAllow

private theorem any_sig (sig : Array Std.U8 4#usize) : ∀ l : List (Array Std.U8 4#usize),
    List.anyM (core.array.equality.PartialEqArray.eq core.cmp.PartialEqU8 sig) l =
      ok (decide (∃ a ∈ l, sig.val = a.val))
  | [] => by simp [List.anyM]; rfl
  | a :: l => by
    rw [List.anyM, NonosExtraction.BoundLabelRefinement.array_eq_array]
    by_cases h : sig.val = a.val
    · simp [h]; rfl
    · simp [h, any_sig sig l]

/-- **A table is readable exactly when its signature is on the list or is an
    OEM table.** -/
theorem readable_iff (sig : Array Std.U8 4#usize) :
    hardware.broker.acpi.table_allow.readable sig =
      ok (decide ((∃ a ∈ hardware.broker.acpi.table_allow.ALLOWED.val, sig.val = a.val) ∨
        sig.val.take 3 = [79#u8, 69#u8, 77#u8])) := by
  unfold hardware.broker.acpi.table_allow.readable
  simp only [lift, Array.to_slice, bind_tc_ok, core.slice.Slice.contains, any_sig]
  by_cases hm : ∃ a ∈ hardware.broker.acpi.table_allow.ALLOWED.val, sig.val = a.val
  · simp [hm]
  · have hl : sig.val.length = 4 := by simp
    simp [hm, core.array.Array.index, core.ops.index.IndexSlice,
      core.slice.index.SliceIndexRangeToUsizeSlice,
      core.slice.index.SliceIndexRangeToUsizeSlice.index, List.slice, hl,
      NonosExtraction.BoundLabelRefinement.slice_eq_array]
    rfl

#print axioms NonosExtraction.AcpiTableAllow.readable_iff

end NonosExtraction.AcpiTableAllow
