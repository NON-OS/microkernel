/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where the MSI of a device write lands, on the extracted code of
`src/drivers/pci/types/msi_message.rs`.

An MSI is a memory write the device makes: the kernel programs the address
and data, and the device writes the data to the address to raise the
interrupt. The address must fall in the local the 0xFEE window of APIC, with the
target the APIC ID of CPU at bit 12, or the write goes to memory instead. The
theorems: every message `new` builds is addressed to 0xFEE00000 plus the
destination ID at bit 12, so inside that 1 MiB window whatever the ID; and the
edge-triggered message `for_local_apic` sends carries exactly the vector asked
for.
-/

import NonosExtraction.DriversPciTypesMsi

open Aeneas Aeneas.Std Result
open nonos_x_drivers_pci_types_msi

set_option linter.hashCommand false

namespace NonosExtraction.MsiMessage

private theorem shifted (dest : Std.U8) :
    ∃ s, UScalar.cast .U64 dest <<< drivers.pci.constants.msi.MSI_ADDRESS_DEST_ID_SHIFT = ok s ∧
      (UScalar.cast .U64 drivers.pci.constants.msi.MSI_ADDRESS_BASE ||| s).val =
        0xFEE00000 + dest.val * 4096 := by
  have hd : dest.val < 256 := dest.bv.isLt
  have cd : (UScalar.cast .U64 dest).val = dest.val := by
    rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt; simp [UScalarTy.numBits]; omega
  have cb : (UScalar.cast .U64 drivers.pci.constants.msi.MSI_ADDRESS_BASE).val = 0xFEE00000 := by
    unfold drivers.pci.constants.msi.MSI_ADDRESS_BASE
    rw [UScalar.cast_val_eq]; rfl
  have hs : (drivers.pci.constants.msi.MSI_ADDRESS_DEST_ID_SHIFT).val = 12 := by
    unfold drivers.pci.constants.msi.MSI_ADDRESS_DEST_ID_SHIFT; rfl
  obtain ⟨s, hsh, hsv, -⟩ := WP.spec_imp_exists
    (U64.ShiftLeft_spec (UScalar.cast .U64 dest) drivers.pci.constants.msi.MSI_ADDRESS_DEST_ID_SHIFT
      (by rw [hs]; decide))
  have h64 : U64.size = 2 ^ 64 := by rw [Std.U64.size_def, Std.U64.numBits_def]; rfl
  have hsv' : s.val = dest.val * 4096 := by
    rw [hsv, hs, cd, Nat.shiftLeft_eq, h64]; apply Nat.mod_eq_of_lt; omega
  refine ⟨s, hsh, ?_⟩
  rw [UScalar.val_or, cb, hsv']
  have := Nat.shiftLeft_add_eq_or_of_lt (a := 0xFEE) (b := dest.val * 4096) (i := 20) (by omega)
  rw [show (4078 <<< 20 : Nat) = 4276092928 from rfl] at this
  omega

/-- **Every MSI is addressed into the local APIC window.** -/
theorem new_addresses_lapic (vector dest : Std.U8) (edge assert : Bool) :
    ∃ m, drivers.pci.types.msi_message.MsiMessage.new vector dest edge assert = ok m ∧
      m.address.val = 0xFEE00000 + dest.val * 4096 ∧
      0xFEE00000 ≤ m.address.val ∧ m.address.val < 0xFEF00000 := by
  obtain ⟨s, hsh, ha⟩ := shifted dest
  have hd : dest.val < 256 := dest.bv.isLt
  unfold drivers.pci.types.msi_message.MsiMessage.new
  simp only [lift, bind_tc_ok, hsh]
  split_ifs <;> exact ⟨_, rfl, ha, by rw [ha]; omega, by rw [ha]; omega⟩

/-- **A local APIC message carries the vector asked for.** -/
theorem for_local_apic_is (vector dest : Std.U8) :
    ∃ m, drivers.pci.types.msi_message.MsiMessage.for_local_apic vector dest = ok m ∧
      m.address.val = 0xFEE00000 + dest.val * 4096 ∧ m.data.val = vector.val := by
  obtain ⟨s, hsh, ha⟩ := shifted dest
  have hv : vector.val < 256 := vector.bv.isLt
  unfold drivers.pci.types.msi_message.MsiMessage.for_local_apic
    drivers.pci.types.msi_message.MsiMessage.new
  simp only [lift, bind_tc_ok, hsh, if_true]
  refine ⟨_, rfl, ha, ?_⟩
  have cv : (UScalar.cast .U32 vector).val = vector.val := by
    rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt; simp [UScalarTy.numBits]; omega
  simp only [UScalar.val_or, UScalar.val_and, cv]
  unfold drivers.pci.constants.msi.MSI_DATA_VECTOR_MASK drivers.pci.constants.msi.MSI_DATA_DELIVERY_FIXED
  simp only [show (255#u32 : Std.U32).val = 2 ^ 8 - 1 from rfl, show (0#u32 : Std.U32).val = 0 from rfl,
    Nat.and_two_pow_sub_one_eq_mod, Nat.or_zero]
  exact Nat.mod_eq_of_lt hv

#print axioms NonosExtraction.MsiMessage.new_addresses_lapic
#print axioms NonosExtraction.MsiMessage.for_local_apic_is

end NonosExtraction.MsiMessage
