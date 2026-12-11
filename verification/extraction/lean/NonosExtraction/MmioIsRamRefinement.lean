/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which firmware memory types the MMIO broker counts as RAM, on the extracted code
of `src/hardware/broker/mmio/forbidden.rs`.

The broker refuses an MMIO grant over anything the boot memory map does not
mark as device memory. The theorem: `is_ram` is false exactly for types 0
(reserved), 11 (memory-mapped I/O) and 12 (memory-mapped I/O port space), and
true for every other type, so a type the kernel does not know is treated as
RAM and refused. It never fails.
-/

import NonosExtraction.ModHardwareBrokerMmioForbidden.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_mmio_forbidden

set_option linter.hashCommand false

namespace NonosExtraction.MmioIsRam

/-- **Everything but reserved and MMIO types counts as RAM.** -/
theorem is_ram_is_the_rule (t : Std.U32) :
    hardware.broker.mmio.forbidden.is_ram t =
      ok (decide (t.val ≠ 0 ∧ t.val ≠ 11 ∧ t.val ≠ 12)) := by
  unfold hardware.broker.mmio.forbidden.is_ram
  split
  · rfl
  · rfl
  · rfl
  · rename_i n0 n1 n2
    have v0 : t.val ≠ 0 := fun e => n0 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have v1 : t.val ≠ 11 := fun e => n1 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have v2 : t.val ≠ 12 := fun e => n2 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    simp [v0, v1, v2]

#print axioms NonosExtraction.MmioIsRam.is_ram_is_the_rule

end NonosExtraction.MmioIsRam
