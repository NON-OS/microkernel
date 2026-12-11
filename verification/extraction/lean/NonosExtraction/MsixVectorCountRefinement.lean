/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How many MSI-X vectors a function has, on the extracted code of
`src/drivers/pci/types/msi.rs`.

The Table Size field of the capability holds the number of table entries less one,
in its low 11 bits. The theorem: for any field the parser can produce (at most
2047) `vector_count` is the field plus one, so between 1 and 2048 entries.
-/

import NonosExtraction.DriversPciTypesMsi

open Aeneas Aeneas.Std Result
open nonos_x_drivers_pci_types_msi

set_option linter.hashCommand false

namespace NonosExtraction.MsixVectorCount

/-- **The count is the table size field plus one.** -/
theorem vector_count_is_size_plus_one (m : drivers.pci.types.msi.MsixInfo)
    (h : m.table_size.val ≤ 2047) :
    ∃ n, drivers.pci.types.msi.MsixInfo.vector_count m = ok n ∧
      n.val = m.table_size.val + 1 ∧ 1 ≤ n.val ∧ n.val ≤ 2048 := by
  obtain ⟨n, hn, hv⟩ := WP.spec_imp_exists (UScalar.add_spec (x := m.table_size) (y := 1#u16)
    (by rw [UScalar.max_UScalarTy_U16_eq, U16.max_eq]; simp; omega))
  simp only [show (1#u16 : Std.U16).val = 1 from rfl] at hv
  exact ⟨n, by unfold drivers.pci.types.msi.MsixInfo.vector_count; exact hn, hv, by omega, by omega⟩

#print axioms NonosExtraction.MsixVectorCount.vector_count_is_size_plus_one

end NonosExtraction.MsixVectorCount
