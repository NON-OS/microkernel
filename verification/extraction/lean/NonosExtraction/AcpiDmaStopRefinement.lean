/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which ACPI devices may be given DMA, on the extracted code of
`src/hardware/broker/dma/acpi_stop.rs`.

The broker maps DMA for a device only when it knows how to stop that device
bus mastering when the capsule goes. The theorems:

- `acpi_stop` knows a stop only for the BLOCK class (0x10), an SD/eMMC host;
  every other ACPI class is `NoDma`;
- `may_map` refuses DMA to an ACPI device of any class but BLOCK, and does not
  restrict devices on other buses, which this rule does not govern.
Neither fails.
-/

import NonosExtraction.ModHardwareBrokerDmaAcpiStop.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_dma_acpi_stop

set_option linter.hashCommand false

namespace NonosExtraction.AcpiDmaStop

theorem acpi_stop_only_block (cls : Std.U32) :
    hardware.broker.dma.acpi_stop.acpi_stop cls =
      ok (if cls.val = 16 then .SdhciResetAll else .NoDma) := by
  unfold hardware.broker.dma.acpi_stop.acpi_stop
  split
  · rfl
  · rename_i n
    have : cls.val ≠ 16 := fun e => n (UScalar.eq_of_val_eq (by rw [e]; rfl))
    rw [if_neg this]

/-- **An ACPI device gets DMA only if it is an SD/eMMC host.** -/
theorem may_map_is_the_rule (bus : Std.U8) (cls : Std.U32) :
    hardware.broker.dma.acpi_stop.may_map bus cls = ok (decide (bus.val ≠ 2 ∨ cls.val = 16)) := by
  have hb : hardware.broker.dma.acpi_stop.BUS_ACPI.val = 2 := by
    unfold hardware.broker.dma.acpi_stop.BUS_ACPI; rfl
  unfold hardware.broker.dma.acpi_stop.may_map
  by_cases h : bus = hardware.broker.dma.acpi_stop.BUS_ACPI
  · simp only [h, bne_self_eq_false, Bool.false_eq_true, if_false, acpi_stop_only_block,
      bind_tc_ok]
    by_cases hc : cls.val = 16
    · simp [hc]
    · simp [hc, hb]
  · have hv : bus.val ≠ 2 := fun e => h (UScalar.eq_of_val_eq (by rw [e, hb]))
    simp [h, hv]

#print axioms NonosExtraction.AcpiDmaStop.acpi_stop_only_block
#print axioms NonosExtraction.AcpiDmaStop.may_map_is_the_rule

end NonosExtraction.AcpiDmaStop
