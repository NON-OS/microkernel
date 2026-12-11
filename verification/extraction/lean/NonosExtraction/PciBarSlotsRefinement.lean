/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How many base address registers a PCI function has, and when a 64-bit BAR
upper half is one of them, on the extracted code of
`src/drivers/pci/bar/slots.rs`.

The header type of a function says how many BARs it carries: six for a device,
two for a bridge, one for a CardBus bridge. Its top bit only says the device
has more functions. The theorems: `bar_slots` reads only the low seven bits,
gives exactly those counts and none for any other header, so never more than
six; and `upper_half_fits` accepts a 64-bit BAR at `index` only when the
register after it is also one of the BARs of the function, so the probe never reads
the upper half from whatever register follows the BARs.
-/

import NonosExtraction.ModDriversPciBarSlots.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_drivers_pci_bar_slots

set_option linter.hashCommand false

namespace NonosExtraction.PciBarSlots

/-- The BAR count for a header type with the multifunction bit cleared. -/
def slots (h : Nat) : Nat := if h = 0 then 6 else if h = 1 then 2 else if h = 2 then 1 else 0

/-- **The count is that of the header type, whatever the multifunction bit.** -/
theorem bar_slots_is_count (header : Std.U8) :
    ∃ r, drivers.pci.bar.slots.bar_slots header = ok r ∧
      r.val = slots (header.val % 128) ∧ r.val ≤ 6 := by
  have hm : (header &&& 127#u8).val = header.val % 128 := Bits.land_low_mask header _ 7 rfl
  unfold drivers.pci.bar.slots.bar_slots
  simp only [lift, bind_tc_ok]
  split
  · rename_i h; have := congrArg UScalar.val h; rw [hm] at this
    exact ⟨_, rfl, by rw [this]; rfl, by decide⟩
  · rename_i h; have := congrArg UScalar.val h; rw [hm] at this
    exact ⟨_, rfl, by rw [this]; rfl, by decide⟩
  · rename_i h; have := congrArg UScalar.val h; rw [hm] at this
    exact ⟨_, rfl, by rw [this]; rfl, by decide⟩
  · rename_i h0 h1 h2
    have n0 : header.val % 128 ≠ 0 := fun e => h0 (UScalar.eq_of_val_eq (by rw [hm, e]; rfl))
    have n1 : header.val % 128 ≠ 1 := fun e => h1 (UScalar.eq_of_val_eq (by rw [hm, e]; rfl))
    have n2 : header.val % 128 ≠ 2 := fun e => h2 (UScalar.eq_of_val_eq (by rw [hm, e]; rfl))
    exact ⟨_, rfl, by simp [slots, n0, n1, n2], by decide⟩

/-- **An upper half is accepted only inside the BARs.** -/
theorem upper_half_fits_iff (index slots : Std.U8) :
    drivers.pci.bar.slots.upper_half_fits index slots = ok (decide (index.val + 1 < slots.val)) := by
  have ci : (UScalar.cast .U16 index).val = index.val := by
    rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt
    have := index.bv.isLt; simp [UScalarTy.numBits] at *; omega
  have cs : (UScalar.cast .U16 slots).val = slots.val := by
    rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt
    have := slots.bv.isLt; simp [UScalarTy.numBits] at *; omega
  obtain ⟨s, hs, hsv⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := UScalar.cast .U16 index) (y := 1#u16) (by
      rw [ci, UScalar.max_UScalarTy_U16_eq, U16.max_eq]; have := index.bv.isLt; simp at *; omega))
  unfold drivers.pci.bar.slots.upper_half_fits
  simp only [lift, bind_tc_ok, hs]
  congr 1
  rw [Bool.eq_iff_iff]; simp only [decide_eq_true_eq]
  rw [UScalar.lt_equiv, hsv, ci, cs]; rfl

#print axioms NonosExtraction.PciBarSlots.bar_slots_is_count
#print axioms NonosExtraction.PciBarSlots.upper_half_fits_iff

end NonosExtraction.PciBarSlots
