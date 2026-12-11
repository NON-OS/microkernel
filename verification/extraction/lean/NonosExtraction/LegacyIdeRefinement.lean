/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which fixed legacy I/O ports a PCI function decodes, on the extracted code of
`src/hardware/broker/legacy/compat.rs`.

An IDE controller in compatibility mode decodes the ISA ports 0x1F0 and
0x170 whatever its BARs say, so the broker must count those ports as the
device when it confines it. Counting them for a device that does not
decode them would refuse another driver ports it may rightly own. The
theorems: a function that is not an IDE controller (class 1, subclass 1) is
given no fixed ports, and neither is an IDE controller with both channels in
native mode, progif bits 0 and 2.
-/

import NonosExtraction.ModHardwareBrokerLegacyCompat.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_legacy_compat

set_option linter.hashCommand false

namespace NonosExtraction.LegacyIde

/-- **Only an IDE controller decodes fixed ports.** -/
theorem ide_other_class (class1 subclass progif : Std.U8)
    (h : class1.val ≠ 1 ∨ subclass.val ≠ 1) :
    hardware.broker.legacy.compat.ide class1 subclass progif =
      ok { bars := Array.repeat 4#usize none } := by
  unfold hardware.broker.legacy.compat.ide
  rcases h with h | h
  · have : class1 ≠ hardware.broker.legacy.compat.IDE_CLASS := fun e => h (by
      rw [e]; unfold hardware.broker.legacy.compat.IDE_CLASS; rfl)
    simp [this]
  · by_cases hc : class1 = hardware.broker.legacy.compat.IDE_CLASS
    · have : subclass ≠ hardware.broker.legacy.compat.IDE_SUBCLASS := fun e => h (by
        rw [e]; unfold hardware.broker.legacy.compat.IDE_SUBCLASS; rfl)
      simp [hc, this]
    · simp [hc]

private theorem pn : hardware.broker.legacy.compat.PRIMARY_NATIVE = ok ⟨(1#u8 : Std.U8).bv.shiftLeft 0⟩ := by
  unfold hardware.broker.legacy.compat.PRIMARY_NATIVE
  show UScalar.shiftLeft_IScalar _ 0#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sn : hardware.broker.legacy.compat.SECONDARY_NATIVE = ok ⟨(1#u8 : Std.U8).bv.shiftLeft 2⟩ := by
  unfold hardware.broker.legacy.compat.SECONDARY_NATIVE
  show UScalar.shiftLeft_IScalar _ 2#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem set_bit (x : Std.U8) (k : Nat) (m : Std.U8) (hm : m.val = 2 ^ k)
    (hb : x.val.testBit k = true) : (x &&& m) ≠ 0#u8 := by
  intro e
  have := congrArg UScalar.val e
  rw [UScalar.val_and, hm, Bits.land_two_pow, hb] at this
  simp at this

/-- **A controller with both channels native decodes no fixed ports.** -/
theorem ide_both_native (class1 subclass progif : Std.U8)
    (h0 : progif.val.testBit 0 = true) (h2 : progif.val.testBit 2 = true) :
    hardware.broker.legacy.compat.ide class1 subclass progif =
      ok { bars := Array.repeat 4#usize none } := by
  unfold hardware.broker.legacy.compat.ide
  simp only [pn, sn, lift, bind_tc_ok,
    if_neg (set_bit progif 0 ⟨(1#u8 : Std.U8).bv.shiftLeft 0⟩ rfl h0),
    if_neg (set_bit progif 2 ⟨(1#u8 : Std.U8).bv.shiftLeft 2⟩ rfl h2)]
  split_ifs <;> rfl

#print axioms NonosExtraction.LegacyIde.ide_other_class
#print axioms NonosExtraction.LegacyIde.ide_both_native

end NonosExtraction.LegacyIde
