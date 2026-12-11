/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which inventory records are platform SD hosts, on the extracted code of
`src/hardware/inventory/platform_sd.rs`.

The SD/eMMC capsule drives the hosts the ACPI capsule publishes. The theorem:
`is_platform_sd_host` is true exactly for a record on the ACPI bus (kind 2)
with class 0x08 and subclass 0x05, the SDHCI class code. It never fails.
-/

import NonosExtraction.InventoryPlatformSd

open Aeneas Aeneas.Std Result
open nonos_x_inventory_platform_sd

set_option linter.hashCommand false

namespace NonosExtraction.PlatformSdHost

/-- **An ACPI record with the SDHCI class code.** -/
theorem is_platform_sd_host_is_the_rule (bus cls sub : Std.U8) :
    platform_sd.is_platform_sd_host bus cls sub =
      ok (decide (bus.val = 2 ∧ cls.val = 8 ∧ sub.val = 5)) := by
  have e : ∀ (x c : Std.U8) (n : Nat), c.val = n → ((x = c) ↔ x.val = n) := fun x c n hc =>
    ⟨fun h => by rw [h, hc], fun h => UScalar.eq_of_val_eq (by rw [h, hc])⟩
  have h2 := e bus platform_sd.BUS_ACPI 2 (by unfold platform_sd.BUS_ACPI; rfl)
  have h8 := e cls platform_sd.PCI_CLASS_SYSTEM 8 (by unfold platform_sd.PCI_CLASS_SYSTEM; rfl)
  have h5 := e sub platform_sd.PCI_SUBCLASS_SDHCI 5
    (by unfold platform_sd.PCI_SUBCLASS_SDHCI; rfl)
  unfold platform_sd.is_platform_sd_host
  simp only [h2, h8, h5]
  by_cases a : bus.val = 2 <;> by_cases b : cls.val = 8 <;> simp [a, b]

#print axioms NonosExtraction.PlatformSdHost.is_platform_sd_host_is_the_rule

end NonosExtraction.PlatformSdHost
