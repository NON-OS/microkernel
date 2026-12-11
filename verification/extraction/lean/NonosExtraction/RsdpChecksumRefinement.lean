/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The extracted extended RSDP checksum is the ACPI checksum.**
`validate_extended_checksum_spec`: `RsdpExtended::validate_extended_checksum`
of src/arch/x86_64/acpi/tables/rsdp_extended.rs, as Aeneas extracted it,
never fails and returns true exactly when the length field is 36 and the
36 bytes of the table, laid out as the structure lies in memory
(`tableBytes`, ACPI 6.5 section 5.2.5.3), sum to zero modulo 256. The
loops are RsdpChecksumLoopsRefinement.lean. Nothing is assumed of the
firmware: any field values are allowed.
-/
import NonosExtraction.RsdpChecksumLoopsRefinement
open Aeneas Aeneas.Std Result
set_option maxHeartbeats 1000000
open nonos_m_arch_x86_64_acpi_tables_rsdp_extended
namespace NonosExtraction.RsdpChecksum

/-- The low `n` bytes of `v`, little-endian. -/
def le (v n : Nat) : List Nat := (List.range n).map (fun k => v / 2 ^ (8 * k) % 256)

/-- The 36 bytes of an ACPI 2.0 RSDP as it lies in memory (ACPI 6.5, 5.2.5.3):
    signature, checksum, OEM id, revision, RSDT address, length, XSDT
    address, extended checksum, reserved. -/
def tableBytes (t : arch.x86_64.acpi.tables.rsdp_extended.RsdpExtended) : List Nat :=
  t.base.signature.val.map (·.val) ++ [t.base.checksum.val] ++ t.base.oem_id.val.map (·.val) ++
    [t.base.revision.val] ++ le t.base.rsdt_address.val 4 ++ le t.length.val 4 ++
    le t.xsdt_address.val 8 ++ [t.extended_checksum.val] ++ t.reserved.val.map (·.val)

theorem tableBytes_length (t : arch.x86_64.acpi.tables.rsdp_extended.RsdpExtended) :
    (tableBytes t).length = 36 := by
  simp [tableBytes, le]

theorem le_length (v w : Nat) : (le v w).length = w := by simp [le]

theorem leTail_drop (v w : Nat) : ∀ k j, w - j = k → leTail v w j = ((le v w).drop j).sum := by
  intro k
  induction k with
  | zero =>
    intro j hk
    have hle : (le v w).length ≤ j := by rw [le_length]; omega
    rw [leTail, if_neg (by omega), List.drop_eq_nil_of_le hle]
    rfl
  | succ k ih =>
    intro j hk
    have hlt : j < (le v w).length := by rw [le_length]; omega
    rw [leTail, if_pos (by omega), ih (j + 1) (by omega)]
    conv_rhs => rw [List.drop_eq_getElem_cons hlt]
    simp [le]

theorem leTail_four (v : Nat) : leTail v 4 0 = (le v 4).sum := by
  simpa using leTail_drop v 4 4 0 rfl

theorem leTail_eight (v : Nat) : leTail v 8 0 = (le v 8).sum := by
  simpa using leTail_drop v 8 8 0 rfl

theorem validate_extended_checksum_spec (t : arch.x86_64.acpi.tables.rsdp_extended.RsdpExtended) :
    arch.x86_64.acpi.tables.rsdp_extended.RsdpExtended.validate_extended_checksum t
      ⦃ b => b = true ↔ t.length.val = 36 ∧ (tableBytes t).sum % 256 = 0 ⦄ := by
  unfold arch.x86_64.acpi.tables.rsdp_extended.RsdpExtended.validate_extended_checksum
  split
  · rename_i h
    simp only [WP.spec_ok]
    have hne : t.length.val ≠ 36 := by
      intro e
      simp only [bne_iff_ne, ne_eq, arch.x86_64.acpi.tables.rsdp_extended.SIZE] at h
      exact h (by scalar_tac)
    simp [hne]
  · rename_i h
    have hl : t.length.val = 36 := by
      simp only [bne_iff_ne, ne_eq, arch.x86_64.acpi.tables.rsdp_extended.SIZE,
        not_not] at h
      rw [h]; rfl
    step*
    rw [s_post, tail_array] at sum2_post
    rw [s1_post, tail_array] at sum3_post
    rw [s2_post, tail_array] at sum4_post
    rw [leTail_four, i_post, UScalar.cast_val_eq] at sum5_post
    rw [leTail_four, i1_post, UScalar.cast_val_eq] at sum6_post
    rw [leTail_eight] at sum7_post
    have h0 : sum.val = (t.base.checksum.val + t.base.revision.val) % 256 := by
      rw [sum_post, core.num.U8.wrapping_add_val_eq]; simp [UScalarTy.numBits, U8.size, U8.numBits]
    have h1 : sum1.val = (sum.val + t.extended_checksum.val) % 256 := by
      rw [sum1_post, core.num.U8.wrapping_add_val_eq]; simp [UScalarTy.numBits, U8.size, U8.numBits]
    have hr : t.base.rsdt_address.val % 2 ^ UScalarTy.U64.numBits = t.base.rsdt_address.val := by
      apply Nat.mod_eq_of_lt; simp [UScalarTy.numBits]; scalar_tac
    have hn : t.length.val % 2 ^ UScalarTy.U64.numBits = t.length.val := by
      apply Nat.mod_eq_of_lt; simp [UScalarTy.numBits]; scalar_tac
    rw [hr] at sum5_post
    rw [hn, hl] at sum6_post
    have hz : sum7 = 0#u8 ↔ sum7.val = 0 := by
      constructor
      · intro e; rw [e]; rfl
      · intro e; scalar_tac
    simp only [decide_eq_true_eq, hz, hl, true_and, tableBytes, List.sum_append, List.sum_cons,
      List.sum_nil]
    omega

end NonosExtraction.RsdpChecksum

#print axioms NonosExtraction.RsdpChecksum.add_bytes_loop_spec
#print axioms NonosExtraction.RsdpChecksum.add_le_loop_spec
#print axioms NonosExtraction.RsdpChecksum.tableBytes_length
#print axioms NonosExtraction.RsdpChecksum.validate_extended_checksum_spec
