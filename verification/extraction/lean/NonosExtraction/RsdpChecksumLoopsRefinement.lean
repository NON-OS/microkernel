/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The two loops of the extended RSDP checksum compute byte sums.**
`add_bytes` and `add_le` of src/arch/x86_64/acpi/tables/rsdp_extended.rs,
as Aeneas extracted them (ModArchX8664AcpiTablesRsdpExtended): from index
`i`, `add_bytes_loop` adds every remaining byte of the slice
(`add_bytes_loop_spec`), and `add_le_loop` adds the little-endian bytes `i`
to `width - 1` of the value (`add_le_loop_spec`), both modulo 256. The
premise `width ≤ 8` is the one the code needs: past it the shift reaches
64 and the call fails; the kernel calls it with 4 and 8.
-/
import NonosExtraction.ModArchX8664AcpiTablesRsdpExtended.Funs
import NonosExtraction.Std.Tactic
open Aeneas Aeneas.Std Result
set_option maxHeartbeats 1000000
open nonos_m_arch_x86_64_acpi_tables_rsdp_extended
namespace NonosExtraction.RsdpChecksum

def tail (bytes : Slice Std.U8) (j : Nat) : Nat := ((bytes.val.drop j).map (·.val)).sum

theorem tail_step (bytes : Slice Std.U8) (j : Nat) (h : j < bytes.val.length) :
    tail bytes j = (bytes.val[j]).val + tail bytes (j + 1) := by
  unfold tail
  rw [List.drop_eq_getElem_cons h]
  simp only [List.map_cons, List.sum_cons]

theorem tail_end (bytes : Slice Std.U8) (j : Nat) (h : bytes.val.length ≤ j) : tail bytes j = 0 := by
  unfold tail; simp [List.drop_eq_nil_of_le h]

@[step]
theorem add_bytes_loop_spec (sum : Std.U8) (bytes : Slice Std.U8) (i : Std.Usize) :
    arch.x86_64.acpi.tables.rsdp_extended.add_bytes_loop sum bytes i
      ⦃ r => r.val = (sum.val + tail bytes i.val) % 256 ⦄ := by
  unfold arch.x86_64.acpi.tables.rsdp_extended.add_bytes_loop
  apply loop.spec_decr_nat (fun (x : Std.U8 × Std.Usize) => bytes.length - x.2.val)
    (fun x => (x.1.val + tail bytes x.2.val) % 256 = (sum.val + tail bytes i.val) % 256)
  case hInv => rfl
  case hBody =>
    intro x hinv
    obtain ⟨s, j⟩ := x
    unfold arch.x86_64.acpi.tables.rsdp_extended.add_bytes_loop.body
    simp only at hinv ⊢
    by_cases hlt : j < Slice.len bytes
    · rw [if_pos hlt]
      step*
      have hj : j.val < bytes.val.length := by scalar_tac
      have ht := tail_step bytes j.val hj
      rw [i2_post] at sum1_post
      have hv : sum1.val = (s.val + (bytes.val[j.val]).val) % 256 := by
        rw [sum1_post, core.num.U8.wrapping_add_val_eq]; simp [UScalarTy.numBits, U8.size, U8.numBits]
      rw [i3_post, hv]
      constructor
      · rw [Nat.mod_add_mod, Nat.add_assoc, ← ht, hinv]
      · have hl : bytes.length = bytes.val.length := rfl
        omega
    · rw [if_neg hlt]
      simp only [WP.spec_ok]
      have hj : bytes.val.length ≤ j.val := by scalar_tac
      rw [tail_end bytes j.val hj] at hinv
      have hs : s.val < 256 := by scalar_tac
      omega

/-- The little-endian bytes `j` to `w - 1` of `v`, summed. -/
def leTail (v w : Nat) (j : Nat) : Nat :=
  if j < w then v / 2 ^ (8 * j) % 256 + leTail v w (j + 1) else 0
termination_by w - j

@[step]
theorem add_le_loop_spec (sum : Std.U8) (value : Std.U64) (width : Std.U32) (i : Std.U32)
    (hw : width.val ≤ 8) :
    arch.x86_64.acpi.tables.rsdp_extended.add_le_loop sum value width i
      ⦃ r => r.val = (sum.val + leTail value.val width.val i.val) % 256 ⦄ := by
  unfold arch.x86_64.acpi.tables.rsdp_extended.add_le_loop
  apply loop.spec_decr_nat (fun (x : Std.U8 × Std.U32) => width.val - x.2.val)
    (fun x => (x.1.val + leTail value.val width.val x.2.val) % 256 =
      (sum.val + leTail value.val width.val i.val) % 256)
  case hInv => rfl
  case hBody =>
    intro x hinv
    obtain ⟨s, j⟩ := x
    unfold arch.x86_64.acpi.tables.rsdp_extended.add_le_loop.body
    simp only at hinv ⊢
    by_cases hlt : j < width
    · rw [if_pos hlt]
      step*
      have hj : j.val < width.val := by scalar_tac
      have hstep : leTail value.val width.val j.val =
          value.val / 2 ^ (8 * j.val) % 256 + leTail value.val width.val (j.val + 1) := by
        rw [leTail, if_pos hj]
      have h3 : i3.val = value.val / 2 ^ (8 * j.val) % 256 := by
        rw [i3_post, UScalar.cast_val_eq, i2_post1, i1_post, Nat.shiftRight_eq_div_pow]
        simp [UScalarTy.numBits]
      have hv : sum1.val = (s.val + i3.val) % 256 := by
        rw [sum1_post, core.num.U8.wrapping_add_val_eq]; simp [UScalarTy.numBits, U8.size, U8.numBits]
      rw [i4_post, hv, h3]
      constructor
      · rw [Nat.mod_add_mod, Nat.add_assoc, ← hstep, hinv]
      · omega
    · rw [if_neg hlt]
      simp only [WP.spec_ok]
      have hj : ¬ j.val < width.val := by scalar_tac
      have hz : leTail value.val width.val j.val = 0 := by rw [leTail, if_neg hj]
      rw [hz] at hinv
      have hs : s.val < 256 := by scalar_tac
      omega

theorem tail_array {n : Std.Usize} (a : Array Std.U8 n) :
    tail a.to_slice 0 = (a.val.map (·.val)).sum := by
  simp [tail, Array.to_slice]

end NonosExtraction.RsdpChecksum
