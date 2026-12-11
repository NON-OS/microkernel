/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which configuration-space accesses the PCI layer lets through, on the extracted
code of `src/drivers/pci/config/check.rs`.

Every read or write of the configuration space of a device passes `check` first.
The theorem: an access it accepts names a device and function that exist, is
one, two or four bytes wide, is aligned to its width, and lies wholly inside
the 4 KiB space: its last byte is below the limit, not only its first.
-/

import NonosExtraction.ModDriversPciConfigCheck.Funs
import NonosExtraction.Bits
import Mathlib.Tactic.IntervalCases

open Aeneas Aeneas.Std Result
open nonos_m_drivers_pci_config_check

set_option linter.hashCommand false

namespace NonosExtraction.PciConfigCheck

/-- What `check` lets through, given the width. -/
private theorem tail (offset : Std.U16)
    (width : Std.U8) (k : Nat) (hk : k ≤ 2) (hw : width.val = 2 ^ k)
    (h : (do
      let i ← lift (UScalar.cast .U16 width)
      let i1 ← i - 1#u16
      let i2 ← lift (offset &&& i1)
      if i2 != 0#u16 then
        ok (core.result.Result.Err (drivers.pci.error.PciError.UnalignedAccess offset width))
      else if offset >= drivers.pci.constants.registers.PCIE_CONFIG_SPACE_SIZE then
        ok (core.result.Result.Err (drivers.pci.error.PciError.InvalidOffset offset))
      else ok (core.result.Result.Ok ())) = ok (.Ok ())) :
    offset.val % width.val = 0 ∧ offset.val + width.val ≤ 4096 := by
  have hc : (UScalar.cast .U16 width).val = width.val := by
    rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt
    have : 2 ^ k ≤ 4 := by interval_cases k <;> decide
    simp [UScalarTy.numBits]; omega
  have hpos : 0 < 2 ^ k := Nat.pow_pos (by decide)
  obtain ⟨i1, hi1, vi1, -⟩ := WP.spec_imp_exists
    (UScalar.sub_spec (x := UScalar.cast .U16 width) (y := 1#u16) (by rw [hc, hw]; simp))
  simp only [show (1#u16 : Std.U16).val = 1 from rfl, hc, hw] at vi1
  have hm : (offset &&& i1).val = offset.val % 2 ^ k := Bits.land_low_mask offset i1 k vi1
  simp only [lift, bind_tc_ok, hi1] at h
  by_cases hz : (offset &&& i1) != 0#u16
  · simp [hz] at h
  · have h0 : offset.val % 2 ^ k = 0 := by
      rw [← hm]; simp at hz; rw [UScalar.val_and]; exact hz
    by_cases ho : offset >= drivers.pci.constants.registers.PCIE_CONFIG_SPACE_SIZE
    · simp [hz, ho] at h
    · have hlt : offset.val < 4096 := by
        have := mt (UScalar.le_equiv _ _).2 ho
        unfold drivers.pci.constants.registers.PCIE_CONFIG_SPACE_SIZE at this
        simpa using this
      rw [hw]; refine ⟨h0, ?_⟩
      interval_cases k <;> simp at h0 ⊢ <;> omega

/-- **An accepted access is inside the device configuration space.** -/
theorem accepted_is_inside (a : drivers.pci.types.address.PciAddress) (offset : Std.U16)
    (width : Std.U8)
    (h : drivers.pci.config.check.check a offset width = ok (.Ok ())) :
    a.device.val ≤ 31 ∧ a.function.val ≤ 7 ∧
      (width.val = 1 ∨ width.val = 2 ∨ width.val = 4) ∧
      offset.val % width.val = 0 ∧ offset.val + width.val ≤ 4096 := by
  unfold drivers.pci.config.check.check at h
  by_cases hd : a.device > drivers.pci.constants.registers.PCI_MAX_DEVICE
  · simp [hd] at h
  by_cases hf : a.function > drivers.pci.constants.registers.PCI_MAX_FUNCTION
  · simp [hd, hf] at h
  have hdv : a.device.val ≤ 31 := by
    have := mt (UScalar.lt_equiv _ _).2 hd
    unfold drivers.pci.constants.registers.PCI_MAX_DEVICE at this; simpa using this
  have hfv : a.function.val ≤ 7 := by
    have := mt (UScalar.lt_equiv _ _).2 hf
    unfold drivers.pci.constants.registers.PCI_MAX_FUNCTION at this; simpa using this
  simp only [hd, hf, if_false] at h
  refine ⟨hdv, hfv, ?_⟩
  split at h
  · simp only [bind_tc_ok, if_true] at h
    exact ⟨Or.inl rfl, tail offset _ 0 (by decide) rfl h⟩
  · simp only [bind_tc_ok, if_true] at h
    exact ⟨Or.inr (Or.inl rfl), tail offset _ 1 (by decide) rfl h⟩
  · simp only [bind_tc_ok, if_true] at h
    exact ⟨Or.inr (Or.inr rfl), tail offset _ 2 (by decide) rfl h⟩
  · simp at h

#print axioms NonosExtraction.PciConfigCheck.accepted_is_inside

end NonosExtraction.PciConfigCheck
