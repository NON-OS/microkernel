/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which configuration-space bits a driver may write through a quirk, on the
extracted code of `src/hardware/broker/pci/quirk_bits/writable.rs`.

Some devices need a driver to flip a few vendor bits in configuration space.
The broker names, per register, a mask of the bits that may change, and
accepts a write only when `only` says it keeps every other bit. The theorems:
`only` accepts a write exactly when every bit outside the mask is the same in
the new value as in the current one; and the EHCI legacy-support rule never
opens a register in the standard 64-byte header, whatever the capability list
says.
-/

import NonosExtraction.ModHardwareBrokerPciQuirkBitsWritable.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_pci_quirk_bits_writable

set_option linter.hashCommand false

namespace NonosExtraction.QuirkWritable

open hardware.broker.pci.quirk_bits.writable

/-- **A write passes exactly when it keeps every bit outside the mask.** -/
theorem only_keeps_the_rest (mask new current : Std.U16) :
    hardware.broker.pci.quirk_bits.writable.only mask new current = ok true ↔
      ∀ i < 16, mask.val.testBit i = false → new.val.testBit i = current.val.testBit i := by
  unfold hardware.broker.pci.quirk_bits.writable.only
  simp only [lift, bind_tc_ok, ok.injEq, decide_eq_true_eq]
  constructor
  · intro h i hi hm
    have := congrArg (fun x : Std.U16 => x.val.testBit i) h
    simp only [UScalar.val_and, UScalar.val_xor, Nat.testBit_and, Nat.testBit_xor,
      Bits.testBit_val_not, hm] at this
    simp [UScalarTy.numBits, hi] at this
    simpa using this
  · intro h
    apply UScalar.eq_of_val_eq
    apply Nat.eq_of_testBit_eq
    intro i
    simp only [UScalar.val_and, UScalar.val_xor, Nat.testBit_and, Nat.testBit_xor,
      Bits.testBit_val_not]
    by_cases hi : i < 16
    · by_cases hm : mask.val.testBit i
      · simp [hm]
      · simp [UScalarTy.numBits, hi, hm, h i hi (by simpa using hm)]
    · rw [Bits.testBit_val_high new i (by simp [UScalarTy.numBits]; omega),
        Bits.testBit_val_high current i (by simp [UScalarTy.numBits]; omega)]
      simp

/-- **The standard header is never opened by the EHCI rule.** -/
theorem ehci_header_closed (before : Array Std.U8 3#usize) (offset : Std.U32)
    (h : offset.val < 64) : hardware.broker.pci.quirk_bits.writable.ehci_legsup before offset = ok none := by
  have hlt : offset < 64#u32 := (UScalar.lt_equiv _ _).2 (by simpa using h)
  obtain ⟨m, hm, -⟩ := WP.spec_imp_exists (UScalar.rem_spec offset (y := 4#u32) (by decide))
  unfold hardware.broker.pci.quirk_bits.writable.ehci_legsup
  simp only [hm, bind_tc_ok, hlt, if_true]

#print axioms NonosExtraction.QuirkWritable.only_keeps_the_rest
#print axioms NonosExtraction.QuirkWritable.ehci_header_closed

end NonosExtraction.QuirkWritable
