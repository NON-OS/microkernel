/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

When the pages of a surface may be lent to a device for DMA, on the extracted code
of `src/hardware/broker/dma/import/rule.rs`.

An import maps the surface of another capsule into the IOVA space of a device, so the
device can read it. The theorems: `admit` lets an import through exactly when
the caller holds the claim of the device, at the epoch it names, and an IOMMU is
translating, so nothing is ever lent to an unconfined device or for a claim
the caller lost; and `admit_surface` lets it through exactly when the caller
holds the surface attached, the surface has pages, and the caller keeps fewer
than eight imports.
-/

import NonosExtraction.ModHardwareBrokerDmaImportRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_dma_import_rule

set_option linter.hashCommand false

namespace NonosExtraction.DmaImportAdmit

/-- **Nothing is lent without a current claim and an IOMMU.** -/
theorem admit_ok_iff (f : hardware.broker.dma.import.rule.Facts) :
    hardware.broker.dma.import.rule.admit f = ok (.Ok ()) ↔
      f.claim = some (true, true) ∧ f.iommu = true := by
  obtain ⟨claim, iommu⟩ := f
  unfold hardware.broker.dma.import.rule.admit
  rcases claim with _ | ⟨_ | _, _ | _⟩ <;> cases iommu <;> simp

/-- **A surface is lent only attached, non-empty, and under the import cap.** -/
theorem admit_surface_ok_iff (attached : Bool) (pages held : Std.Usize) :
    hardware.broker.dma.import.rule.admit_surface attached pages held = ok (.Ok ()) ↔
      attached = true ∧ pages.val ≠ 0 ∧ held.val < 8 := by
  unfold hardware.broker.dma.import.rule.admit_surface
  cases attached <;> simp [hardware.broker.dma.import.rule.MAX_IMPORTS, UScalar.eq_equiv,
    UScalar.le_equiv] <;> split_ifs <;> simp_all

#print axioms NonosExtraction.DmaImportAdmit.admit_ok_iff
#print axioms NonosExtraction.DmaImportAdmit.admit_surface_ok_iff

end NonosExtraction.DmaImportAdmit
