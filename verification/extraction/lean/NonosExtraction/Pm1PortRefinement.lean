/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which I/O port the power button is read and armed through, on the extracted
code of `src/arch/x86_64/acpi/hw/power_button.rs` and `power_button_arm.rs`.

The status of the PM1 event block half is read to see a button press and its
enable half written to arm the button, each with one 16-bit port cycle. A
port taken from a register that is not a plain 16-bit port register would
send that cycle to whatever else decodes the address. The theorems: a port
either function returns is the address of its half of the block, and that
half is in port space, exactly 16 bits wide at bit 0, at a nonzero address
below 0x10000.
-/

import NonosExtraction.ModArchX8664AcpiHwPowerButton.Funs
import NonosExtraction.ModArchX8664AcpiHwPowerButtonArm.Funs

open Aeneas Aeneas.Std Result

set_option linter.hashCommand false

namespace NonosExtraction.Pm1Port

private theorem bind_ok {α β : Type} {m : Result α} {k : α → Result β} {v : β}
    (h : (m >>= k) = ok v) : ∃ a, m = ok a ∧ k a = ok v := by
  cases m with
  | ok a => exact ⟨a, rfl, h⟩
  | fail e => cases h
  | div => cases h

section
open nonos_m_arch_x86_64_acpi_hw_power_button

/-- **The status port is a plain 16-bit port register address.** -/
theorem io_status_port_plain (evt : arch.x86_64.acpi.hw.gas.Gas)
    (p : Std.U16)
    (h : arch.x86_64.acpi.hw.power_button.io_status_port evt =
      ok (some p)) :
    ∃ sts en, arch.x86_64.acpi.hw.sleep.pm1_halves evt =
        ok (sts, en) ∧
      sts.space = arch.x86_64.acpi.hw.gas.SPACE_SYSTEM_IO ∧
      sts.bit_width = 16#u8 ∧ sts.bit_offset = 0#u8 ∧ sts.address.val ≠ 0 ∧
      sts.address.val ≤ 65535 ∧ p.val = sts.address.val := by
  unfold arch.x86_64.acpi.hw.power_button.io_status_port at h
  obtain ⟨⟨sts, en⟩, hh, h⟩ := bind_ok h
  refine ⟨sts, en, hh, ?_⟩
  have hM : (UScalar.cast .U64 core.num.U16.MAX).val = 65535 := by
    simp [core.num.U16.MAX, UScalarTy.numBits]; rfl
  by_cases c1 : sts.space = arch.x86_64.acpi.hw.gas.SPACE_SYSTEM_IO
  swap
  · simp [c1, core.bool.Bool.then_some, lift] at h
  by_cases c2 : sts.bit_width = 16#u8
  swap
  · simp [c1, c2, core.bool.Bool.then_some, lift] at h
  by_cases c3 : sts.bit_offset = 0#u8
  swap
  · simp [c1, c2, c3, core.bool.Bool.then_some, lift] at h
  by_cases c4 : sts.address = 0#u64
  · simp [c1, c2, c3, c4, core.bool.Bool.then_some, lift] at h
  have c4' : sts.address.val ≠ 0 := fun e => c4 (UScalar.eq_of_val_eq (by simpa using e))
  by_cases c5 : sts.address.val ≤ 65535
  swap
  · simp [c1, c2, c3, core.bool.Bool.then_some, lift, UScalar.le_equiv, hM, c4', c5] at h
  simp [c1, c2, c3, core.bool.Bool.then_some, lift, UScalar.le_equiv, hM, c4', c5] at h
  subst h
  refine ⟨c1, c2, c3, c4', c5, ?_⟩
  simp [UScalar.cast_val_eq, UScalarTy.numBits]; omega

end

section
open nonos_m_arch_x86_64_acpi_hw_power_button_arm

/-- **The enable port is a plain 16-bit port register address.** -/
theorem io_enable_port_plain (evt : arch.x86_64.acpi.hw.gas.Gas)
    (p : Std.U16)
    (h : arch.x86_64.acpi.hw.power_button_arm.io_enable_port evt =
      ok (some p)) :
    ∃ sts en, arch.x86_64.acpi.hw.sleep.pm1_halves evt =
        ok (sts, en) ∧
      en.space = arch.x86_64.acpi.hw.gas.SPACE_SYSTEM_IO ∧
      en.bit_width = 16#u8 ∧ en.bit_offset = 0#u8 ∧ en.address.val ≠ 0 ∧
      en.address.val ≤ 65535 ∧ p.val = en.address.val := by
  unfold arch.x86_64.acpi.hw.power_button_arm.io_enable_port at h
  obtain ⟨⟨sts, en⟩, hh, h⟩ := bind_ok h
  refine ⟨sts, en, hh, ?_⟩
  have hM : (UScalar.cast .U64 core.num.U16.MAX).val = 65535 := by
    simp [core.num.U16.MAX, UScalarTy.numBits]; rfl
  by_cases c1 : en.space = arch.x86_64.acpi.hw.gas.SPACE_SYSTEM_IO
  swap
  · simp [c1, core.bool.Bool.then_some, lift] at h
  by_cases c2 : en.bit_width = 16#u8
  swap
  · simp [c1, c2, core.bool.Bool.then_some, lift] at h
  by_cases c3 : en.bit_offset = 0#u8
  swap
  · simp [c1, c2, c3, core.bool.Bool.then_some, lift] at h
  by_cases c4 : en.address = 0#u64
  · simp [c1, c2, c3, c4, core.bool.Bool.then_some, lift] at h
  have c4' : en.address.val ≠ 0 := fun e => c4 (UScalar.eq_of_val_eq (by simpa using e))
  by_cases c5 : en.address.val ≤ 65535
  swap
  · simp [c1, c2, c3, core.bool.Bool.then_some, lift, UScalar.le_equiv, hM, c4', c5] at h
  simp [c1, c2, c3, core.bool.Bool.then_some, lift, UScalar.le_equiv, hM, c4', c5] at h
  subst h
  refine ⟨c1, c2, c3, c4', c5, ?_⟩
  simp [UScalar.cast_val_eq, UScalarTy.numBits]; omega

end

#print axioms NonosExtraction.Pm1Port.io_status_port_plain
#print axioms NonosExtraction.Pm1Port.io_enable_port_plain

end NonosExtraction.Pm1Port
