/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What the extended capability register of a VT-d unit says it can do, on the
extracted code of `src/arch/x86_64/iommu/regs/cap/extended.rs`.

The kernel turns on interrupt remapping, queued invalidation, snoop control
and x2APIC-format remapping only on a unit that reports them. A test that read
the wrong bit would enable a feature the hardware lacks, or skip one it has.
The theorems: each test is exactly its ECAP bit, as the VT-d specification
places it: queued invalidation bit 1, interrupt remapping bit 3, extended
interrupt mode bit 4, snoop control bit 7.
-/

import NonosExtraction.CapExtended

open Aeneas Aeneas.Std Result
open nonos_x_cap_extended

set_option linter.hashCommand false

namespace NonosExtraction.CapExtendedBits

private theorem bit (ecap : Std.U64) (k : Nat) (s : Std.U64) (hs : s.val = 2 ^ k) :
    (ecap &&& s != 0#u64) = ecap.val.testBit k := by
  have : (ecap &&& s).val = (ecap.val.testBit k).toNat * 2 ^ k := by
    rw [UScalar.val_and, hs, Nat.and_two_pow]
  cases h : ecap.val.testBit k
  · rw [h] at this
    have e : ecap &&& s = 0#u64 := UScalar.eq_of_val_eq (by rw [this]; simp)
    simp [e]
  · rw [h] at this
    have e : ecap &&& s ≠ 0#u64 := fun e => by
      have := congrArg UScalar.val e; simp_all
    simp [e]

theorem queued_invalidation_is_bit_1 (ecap : Std.U64) :
    extended.queued_invalidation ecap = ok (ecap.val.testBit 1) := by
  unfold extended.queued_invalidation
  rw [show (1#u64 <<< 1#i32) = ok 2#u64 from rfl]
  simp only [lift, bind_tc_ok, bit ecap 1 2#u64 rfl]

theorem interrupt_remapping_is_bit_3 (ecap : Std.U64) :
    extended.interrupt_remapping ecap = ok (ecap.val.testBit 3) := by
  unfold extended.interrupt_remapping
  rw [show (1#u64 <<< 3#i32) = ok 8#u64 from rfl]
  simp only [lift, bind_tc_ok, bit ecap 3 8#u64 rfl]

theorem extended_interrupt_mode_is_bit_4 (ecap : Std.U64) :
    extended.extended_interrupt_mode ecap = ok (ecap.val.testBit 4) := by
  unfold extended.extended_interrupt_mode
  rw [show (1#u64 <<< 4#i32) = ok 16#u64 from rfl]
  simp only [lift, bind_tc_ok, bit ecap 4 16#u64 rfl]

theorem snoop_control_is_bit_7 (ecap : Std.U64) :
    extended.snoop_control ecap = ok (ecap.val.testBit 7) := by
  unfold extended.snoop_control
  rw [show (1#u64 <<< 7#i32) = ok 128#u64 from rfl]
  simp only [lift, bind_tc_ok, bit ecap 7 128#u64 rfl]

#print axioms NonosExtraction.CapExtendedBits.queued_invalidation_is_bit_1
#print axioms NonosExtraction.CapExtendedBits.interrupt_remapping_is_bit_3
#print axioms NonosExtraction.CapExtendedBits.extended_interrupt_mode_is_bit_4
#print axioms NonosExtraction.CapExtendedBits.snoop_control_is_bit_7

end NonosExtraction.CapExtendedBits
