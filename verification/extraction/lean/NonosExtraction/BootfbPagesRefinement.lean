/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which pages a span reaches, and whether two spans share one, on the extracted
code of `src/hardware/broker/bootfb/cover_rule.rs`.

The broker decides whether a memory BAR covers the boot framebuffer by
widening both to whole pages and asking whether they meet. A span cut short
would let the last page of the framebuffer fall outside the BAR that maps it. The
theorems: `pages` starts at the page holding the first byte of the span and ends
at or past its last byte, on a page boundary when the end fits in 64 bits and
at the top of the address space when it does not; and `meets` holds exactly
when the two page spans share an address, so it is symmetric.
-/

import NonosExtraction.ModHardwareBrokerBootfbCoverRule.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_bootfb_cover_rule

set_option linter.hashCommand false

namespace NonosExtraction.BootfbPages

open hardware.broker.bootfb.cover_rule

/-- **The page span reaches from the page of the first byte past the last byte.** -/
theorem pages_cover (base len : Std.U64) :
    ∃ first end1, hardware.broker.bootfb.cover_rule.pages base len = ok (first, end1) ∧
      first.val = base.val / 4096 * 4096 ∧
      (end1.val = 2 ^ 64 - 1 ∨ (base.val + len.val ≤ end1.val ∧ end1.val % 4096 = 0)) := by
  have hmax : U64.max = 2 ^ 64 - 1 := by rw [U64.max_eq]; rfl
  have hp : PAGE.val = 4096 := by unfold PAGE; rfl
  obtain ⟨i, hi, hiv, -⟩ := WP.spec_imp_exists
    (UScalar.sub_spec (x := PAGE) (y := 1#u64) (by rw [hp]; simp))
  simp only [hp, show (1#u64 : Std.U64).val = 1 from rfl] at hiv
  have hmask : i.val = 2 ^ 12 - 1 := by rw [hiv]; rfl
  have hf : (base &&& ~~~i).val = base.val / 4096 * 4096 := Bits.land_not_low_mask base i 12 hmask
  have hM : (core.num.U64.MAX).val = 2 ^ 64 - 1 := by unfold core.num.U64.MAX; rfl
  unfold hardware.broker.bootfb.cover_rule.pages
  simp only [hi, lift, bind_tc_ok]
  have h1 := U64.checked_add_bv_spec base len
  cases he : U64.checked_add base len with
  | none =>
    exact ⟨_, _, rfl, hf, Or.inl hM⟩
  | some e =>
    rw [he] at h1
    obtain ⟨-, hev, -⟩ := h1
    have h2 := U64.checked_add_bv_spec e i
    cases hu : U64.checked_add e i with
    | none =>
      simp only [hu]
      exact ⟨_, _, rfl, hf, Or.inl hM⟩
    | some up =>
      rw [hu] at h2
      obtain ⟨-, hupv, -⟩ := h2
      have hu' : (up &&& ~~~i).val = up.val / 4096 * 4096 := Bits.land_not_low_mask up i 12 hmask
      simp only [hu]
      refine ⟨_, _, rfl, hf, Or.inr ⟨?_, ?_⟩⟩
      · rw [hu', hupv, hev, hiv]
        have := Nat.lt_div_mul_add (a := base.val + len.val + 4095) (b := 4096) (by decide)
        omega
      · rw [hu']; exact Nat.mul_mod_left _ _

/-- **Two page spans meet exactly when they share an address.** -/
theorem meets_iff (a b : Std.U64 × Std.U64) :
    hardware.broker.bootfb.cover_rule.meets a b = ok (decide (a.1.val < b.2.val ∧ b.1.val < a.2.val)) := by
  obtain ⟨a0, a1⟩ := a
  obtain ⟨b0, b1⟩ := b
  unfold hardware.broker.bootfb.cover_rule.meets
  simp only [UScalar.lt_equiv]
  by_cases h : a0.val < b1.val <;> simp [h]

theorem meets_symm (a b : Std.U64 × Std.U64) : hardware.broker.bootfb.cover_rule.meets a b = hardware.broker.bootfb.cover_rule.meets b a := by
  rw [meets_iff, meets_iff]; congr 1; simp only [decide_eq_decide]; tauto

#print axioms NonosExtraction.BootfbPages.pages_cover
#print axioms NonosExtraction.BootfbPages.meets_iff
#print axioms NonosExtraction.BootfbPages.meets_symm

end NonosExtraction.BootfbPages
