/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The command word a PCI function gets at boot, on the extracted code of
`src/bus/pci/assign/boot_command.rs`.

Bus mastering lets a device read and write memory on its own. The theorem:
`boot_command` keeps every bit of the command word it found except bus
mastering, which it turns off for every function that is not a display
controller (class 0x03). Only a display controller keeps the bus mastering it
was found with. It never fails.
-/

import NonosExtraction.AssignBootCommand
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_x_assign_boot_command

set_option linter.hashCommand false

namespace NonosExtraction.PciBootCommand

private theorem bm : boot_command.BUS_MASTER = ok 4#u16 := by unfold boot_command.BUS_MASTER; rfl

/-- **Bus mastering off unless a display; every other bit as found.** -/
theorem boot_command_is_the_rule (found : Std.U16) (cls : Std.U8) :
    ∃ r, boot_command.boot_command found cls = ok r ∧ ∀ i,
      r.val.testBit i =
        if i = 2 then (cls.val = 3 && found.val.testBit 2)
        else found.val.testBit i := by
  have hd : (boot_command.CLASS_DISPLAY).val = 3 := by unfold boot_command.CLASS_DISPLAY; rfl
  by_cases hc : cls = boot_command.CLASS_DISPLAY
  · have hcv : cls.val = 3 := by rw [hc, hd]
    refine ⟨found, ?_, fun i => ?_⟩
    · unfold boot_command.boot_command; simp only [hc, if_true]
    · by_cases h2 : i = 2
      · subst h2; simp [hcv]
      · simp [h2]
  · have hcv : cls.val ≠ 3 := fun e => hc (UScalar.eq_of_val_eq (by rw [e, hd]))
    refine ⟨found &&& ~~~4#u16, ?_, fun i => ?_⟩
    · unfold boot_command.boot_command; simp only [bm, lift, bind_tc_ok, hc, if_false]
    · rw [UScalar.val_and, Nat.testBit_and, Bits.testBit_val_not,
        show (4#u16 : Std.U16).val = 2 ^ 2 from rfl, Nat.testBit_two_pow]
      by_cases hi : i < 16
      · by_cases h2 : i = 2
        · subst h2; simp [hcv]
        · simp [h2, hi, Ne.symm h2, UScalarTy.numBits]
      · rw [Bits.testBit_val_high found i (by simp [UScalarTy.numBits]; omega)]
        have : i ≠ 2 := by omega
        simp [this]

#print axioms NonosExtraction.PciBootCommand.boot_command_is_the_rule

end NonosExtraction.PciBootCommand
