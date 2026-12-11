/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

When the kernel has enough entropy to seed its generator, on the extracted code
of `src/crypto/util/rng/entropy/credit.rs`.

A seed is 32 bytes. Bytes from the source count of the CPU in full; bytes handed
in by a capsule count for at most half a seed. The theorems: `enough` is that
rule exactly, and in particular a capsule, however much it supplies, can never
make a seed unless the CPU has given at least 16 bytes of its own.
-/

import NonosExtraction.EntropyCredit

open Aeneas Aeneas.Std Result
open nonos_x_entropy_credit

set_option linter.hashCommand false

namespace NonosExtraction.EntropySeedRule

private theorem max_credit : credit.MAX_CREDIT = ok 16#usize := by
  unfold credit.MAX_CREDIT credit.SEED_BYTES; rfl

private theorem min_val (x y : Std.Usize) :
    (core.cmp.impls.OrdUsize.min x y).val = min x.val y.val := by
  simp only [core.cmp.impls.OrdUsize.min]
  split <;> rename_i h <;> simp only [UScalar.lt_equiv] at h <;> omega

/-- **The seed rule.** CPU bytes count in full, capsule bytes up to sixteen. -/
theorem enough_is_the_rule (cpu capsule : Std.Usize) (hfit : cpu.val + 16 ≤ Usize.max) :
    credit.enough cpu capsule = ok (decide (32 ≤ cpu.val + min capsule.val 16)) := by
  have hm := min_val capsule 16#usize
  simp only [show (16#usize : Std.Usize).val = 16 from rfl] at hm
  obtain ⟨s, hs, hsv⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := cpu) (y := core.cmp.impls.OrdUsize.min capsule 16#usize) (by
      rw [UScalar.max_USize_eq, hm]; omega))
  unfold credit.enough
  simp only [max_credit, lift, bind_tc_ok, hs]
  congr 1
  have hseed : credit.SEED_BYTES.val = 32 := by unfold credit.SEED_BYTES; rfl
  have hsv' : s.val = cpu.val + min capsule.val 16 := by rw [hsv, hm]
  rw [Bool.eq_iff_iff]
  simp only [decide_eq_true_eq, ge_iff_le]
  rw [UScalar.le_equiv, hseed, hsv']

/-- **A capsule alone never makes a seed.** -/
theorem capsule_alone_is_not_enough (cpu capsule : Std.Usize) (hcpu : cpu.val < 16) :
    credit.enough cpu capsule = ok false := by
  have hfit : cpu.val + 16 ≤ Usize.max := by
    have := Usize.max_succ_eq_pow
    cases System.Platform.numBits_eq <;> simp_all <;> omega
  rw [enough_is_the_rule cpu capsule hfit]
  congr 1; simp only [decide_eq_false_iff_not]; omega

#print axioms NonosExtraction.EntropySeedRule.enough_is_the_rule
#print axioms NonosExtraction.EntropySeedRule.capsule_alone_is_not_enough

end NonosExtraction.EntropySeedRule
