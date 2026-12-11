/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How wide each bus cycle to an ACPI generic address is, on the extracted code
of `src/arch/x86_64/acpi/hw/gas.rs`.

Firmware describes PM1, reset and GPE registers as generic addresses and the
kernel picks the width of each access from them. An access wider than the bus
allows would reach a neighbouring register, and port space has no 64-bit
cycle on x86. The theorem: whatever the firmware wrote, `access_bits` returns a
width of at most 64 bits, and at most 32 for a register in port space.
-/

import NonosExtraction.ModArchX8664AcpiHwGas.Funs

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_acpi_hw_gas

set_option linter.hashCommand false
set_option maxHeartbeats 4000000

namespace NonosExtraction.GasAccessBits

private theorem bind_ok {α β : Type} {m : Result α} {k : α → Result β} {v : β}
    (h : (m >>= k) = ok v) : ∃ a, m = ok a ∧ k a = ok v := by
  cases m with
  | ok a => exact ⟨a, rfl, h⟩
  | fail e => cases h
  | div => cases h

private theorem clamp (sp : Std.U8) (x b : Std.U8)
    (h : (do
      let bits ← if x > 64#u8 then ok 64#u8 else ok x
      if sp = arch.x86_64.acpi.hw.gas.SPACE_SYSTEM_IO then
        if bits > 32#u8 then ok 32#u8 else ok bits
      else ok bits) = ok b) :
    b.val ≤ 64 ∧ (sp = arch.x86_64.acpi.hw.gas.SPACE_SYSTEM_IO → b.val ≤ 32) := by
  have e64 : (64#u8 : Std.U8).val = 64 := rfl
  have e32 : (32#u8 : Std.U8).val = 32 := rfl
  by_cases h1 : x > 64#u8 <;> by_cases h2 : sp = arch.x86_64.acpi.hw.gas.SPACE_SYSTEM_IO <;>
    simp only [h1, h2, if_true, if_false, bind_tc_ok] at h
  all_goals (try split_ifs at h with h3)
  all_goals (simp only [ok.injEq] at h; subst h)
  all_goals (simp only [gt_iff_lt, UScalar.lt_equiv, e64, e32] at *)
  all_goals (refine ⟨by omega, fun hs => ?_⟩)
  all_goals (first | omega | exact absurd hs h2)

/-- **An access is never wider than 64 bits, nor 32 in port space.** -/
theorem access_bits_bounded (g : arch.x86_64.acpi.hw.gas.Gas) (b : Std.U8)
    (h : arch.x86_64.acpi.hw.gas.Gas.access_bits g = ok b) :
    b.val ≤ 64 ∧ (g.space = arch.x86_64.acpi.hw.gas.SPACE_SYSTEM_IO → b.val ≤ 32) := by
  unfold arch.x86_64.acpi.hw.gas.Gas.access_bits at h
  repeat (first | exact clamp _ _ _ h | (obtain ⟨_, _, h⟩ := bind_ok h) | (split at h))

/-- **The span is the offset plus the width, or one access unit when the width is blank.** -/
theorem span_bits_spec (g : arch.x86_64.acpi.hw.gas.Gas) (s : Std.U16)
    (h : arch.x86_64.acpi.hw.gas.Gas.span_bits g = ok s) :
    (g.bit_width.val = 0 ∧ s.val ≤ 64) ∨
      (g.bit_width.val ≠ 0 ∧ s.val = g.bit_offset.val + g.bit_width.val) := by
  unfold arch.x86_64.acpi.hw.gas.Gas.span_bits at h
  simp only [lift, bind_tc_ok] at h
  obtain ⟨sp, hsp, h⟩ := bind_ok h
  obtain ⟨z, hz, hzv⟩ := WP.spec_imp_exists (UScalar.add_spec (x := UScalar.cast .U16 g.bit_offset)
    (y := UScalar.cast .U16 g.bit_width) (by scalar_tac))
  rw [hz, ok.injEq] at hsp; subst hsp
  by_cases hw : g.bit_width = 0#u8
  · simp only [hw, if_true] at h
    obtain ⟨a, ha, h⟩ := bind_ok h
    simp only [ok.injEq] at h; subst h
    have := (access_bits_bounded g a ha).1
    left
    refine ⟨by simp [hw], ?_⟩
    simp [UScalarTy.numBits]; omega
  · simp only [hw, if_false, ok.injEq] at h; subst h
    right
    refine ⟨fun e => hw (UScalar.eq_of_val_eq (by simpa using e)), ?_⟩
    rw [hzv]; simp

#print axioms NonosExtraction.GasAccessBits.access_bits_bounded
#print axioms NonosExtraction.GasAccessBits.span_bits_spec

end NonosExtraction.GasAccessBits
