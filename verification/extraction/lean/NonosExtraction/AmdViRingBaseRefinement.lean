/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The base register of an AMD-Vi command buffer or event log, on the extracted
code of `src/arch/x86_64/iommu/amd_vi/regs.rs`.

The register holds the physical base of the ring in bits 51:12 and the log2 of its
entry count in bits 59:56. A base with stray low bits, or bits above 51, would
point the IOMMU at memory the kernel did not give it; a wrong length would let
it walk past the ring. The theorem: `ring_base` keeps only bits 51:12 of the
address, so the base is 4 KiB aligned and below 2^52, and sets the length
field to 8 (256 entries) with nothing else above bit 51.
-/

import NonosExtraction.AmdViRegs

open Aeneas Aeneas.Std Result
open nonos_x_amd_vi_regs

set_option linter.hashCommand false

namespace NonosExtraction.AmdViRingBase

/-- **The base is the page-aligned address below 2^52, the length 256 entries.** -/
theorem ring_base_fields (phys : Std.U64) :
    ∃ r, regs.ring_base phys = ok r ∧
      r.val = (phys.val &&& 0x000FFFFFFFFFF000) + 8 * 2 ^ 56 ∧
      (phys.val &&& 0x000FFFFFFFFFF000) % 4096 = 0 ∧
      (phys.val &&& 0x000FFFFFFFFFF000) < 2 ^ 52 := by
  have hm : (4503599627366400#u64 : Std.U64).val = 0x000FFFFFFFFFF000 := rfl
  have hlt : (phys.val &&& 0x000FFFFFFFFFF000) < 2 ^ 52 :=
    lt_of_le_of_lt Nat.and_le_right (by decide)
  have hal : (phys.val &&& 0x000FFFFFFFFFF000) % 4096 = 0 := by
    rw [show (4096 : Nat) = 2 ^ 12 from rfl, ← Nat.and_two_pow_sub_one_eq_mod, Nat.and_assoc,
      show ((4503599627366400 : Nat) &&& (2 ^ 12 - 1)) = 0 by decide, Nat.and_zero]
  have hs : (regs.RING_LOG2 <<< 56#i32) = ok ⟨BitVec.ofNat 64 (8 * 2 ^ 56)⟩ := by
    unfold regs.RING_LOG2; rfl
  refine ⟨_, by unfold regs.ring_base; simp only [lift, bind_tc_ok, hs]; rfl, ?_, hal, hlt⟩
  rw [UScalar.val_or, UScalar.val_and, hm]
  have hv : (⟨BitVec.ofNat 64 (8 * 2 ^ 56)⟩ : Std.U64).val = 8 * 2 ^ 56 := rfl
  rw [hv, Nat.lor_comm]
  have := Nat.shiftLeft_add_eq_or_of_lt (a := 8) (b := phys.val &&& 0x000FFFFFFFFFF000) (i := 56)
    (by omega)
  rw [Nat.shiftLeft_eq] at this
  omega

#print axioms NonosExtraction.AmdViRingBase.ring_base_fields

end NonosExtraction.AmdViRingBase
