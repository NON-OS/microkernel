/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Whether a decoded BAR is there, on the extracted code of
`src/drivers/pci/types/bar.rs`.

The theorem: `is_present` is false exactly for the not-present BAR, and true
for every decoded memory or port BAR, so a driver never maps a slot that holds
nothing and never skips one that holds a region.
-/

import NonosExtraction.ModDriversPciTypesBar.Funs

open Aeneas Aeneas.Std Result
open nonos_m_drivers_pci_types_bar

set_option linter.hashCommand false

namespace NonosExtraction.PciBarPresent

/-- **Present is every BAR but the empty one.** -/
theorem is_present_iff (b : drivers.pci.types.bar.PciBar) :
    drivers.pci.types.bar.PciBar.is_present b = ok true ↔
      b ≠ drivers.pci.types.bar.PciBar.NotPresent := by
  cases b <;> simp [drivers.pci.types.bar.PciBar.is_present]

/-- The empty BAR is not present. -/
theorem not_present_is_absent :
    drivers.pci.types.bar.PciBar.is_present drivers.pci.types.bar.PciBar.NotPresent = ok false := by
  simp [drivers.pci.types.bar.PciBar.is_present]

#print axioms NonosExtraction.PciBarPresent.is_present_iff
#print axioms NonosExtraction.PciBarPresent.not_present_is_absent

end NonosExtraction.PciBarPresent
