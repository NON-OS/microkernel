/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The core type of a hybrid CPU, on the extracted code of
`src/arch/x86_64/cpu/hybrid.rs`.

CPUID leaf 0x1A reports the core type in the top byte of EAX: 0x40 for a
performance core, 0x20 for an efficiency (Atom) core. The theorem: `core_type`
reads exactly that byte, and every other value is `Other`. It never fails.
-/

import NonosExtraction.ModArchX8664CpuHybrid.Funs

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_cpu_hybrid

set_option linter.hashCommand false

namespace NonosExtraction.CpuHybrid

/-- The core type the top byte names. -/
def typeOf (b : Nat) : arch.x86_64.cpu.hybrid.CoreType :=
  if b = 64 then .Core else if b = 32 then .Atom else .Other

/-- **The core type is the top byte of EAX.** -/
theorem core_type_reads_the_top_byte (eax : Std.U32) :
    arch.x86_64.cpu.hybrid.core_type eax = ok (typeOf (eax.val / 2 ^ 24)) := by
  obtain ⟨t, ht, htv, -⟩ := WP.spec_imp_exists
    (U32.ShiftRight_IScalar_spec eax 24#i32 (by decide) (by decide))
  rw [show (24#i32 : Std.I32).toNat = 24 from rfl, Nat.shiftRight_eq_div_pow] at htv
  unfold arch.x86_64.cpu.hybrid.core_type
  simp only [ht, bind_tc_ok]
  split
  · have : eax.val / 2 ^ 24 = 64 := by rw [← htv]; rfl
    rw [typeOf, if_pos this]
  · have : eax.val / 2 ^ 24 = 32 := by rw [← htv]; rfl
    rw [typeOf, if_neg (by omega), if_pos this]
  · rename_i n1 n2
    have v1 : eax.val / 2 ^ 24 ≠ 64 := fun e => n1 (UScalar.eq_of_val_eq (by rw [htv, e]; rfl))
    have v2 : eax.val / 2 ^ 24 ≠ 32 := fun e => n2 (UScalar.eq_of_val_eq (by rw [htv, e]; rfl))
    rw [typeOf, if_neg v1, if_neg v2]

#print axioms NonosExtraction.CpuHybrid.core_type_reads_the_top_byte

end NonosExtraction.CpuHybrid
