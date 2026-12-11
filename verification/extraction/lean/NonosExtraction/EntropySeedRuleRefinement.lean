/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

When the kernel has enough entropy to seed its generator, on the extracted code
of `src/crypto/util/rng/entropy/credit.rs`.

A seed is 32 bytes. Bytes from the source of the CPU and bytes a device vouched
for (the seed of the firmware with RNG_FIRMWARE, TPM2_GetRandom) count in full; bytes
handed in by a capsule count for at most half a seed. The sums saturate, and a
saturated sum is already past a seed, so the rule holds as plain arithmetic.
The theorems: `enough` is that rule exactly, and in particular a capsule,
however much it supplies, can never make a seed unless the CPU and the devices
have given at least 16 bytes between them.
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

private theorem sat_val (x y : Std.Usize) :
    (core.num.Usize.saturating_add x y).val = min Usize.max (x.val + y.val) := by
  simp only [core.num.Usize.saturating_add, UScalar.saturating_add, UScalar.max_USize_eq]
  show (BitVec.ofNat _ _).toNat = _
  rw [BitVec.toNat_ofNat]
  apply Nat.mod_eq_of_lt
  have := Usize.max_succ_eq_pow
  show _ < 2 ^ System.Platform.numBits
  omega

private theorem seed_fits : 32 ≤ Usize.max := by
  have := Usize.max_succ_eq_pow
  cases System.Platform.numBits_eq <;> simp_all

/-- **The seed rule.** CPU and vouched device bytes count in full, capsule
    bytes up to sixteen; the saturating sums change no answer. -/
theorem enough_is_the_rule (cpu device capsule : Std.Usize) :
    credit.enough cpu device capsule =
      ok (decide (32 ≤ cpu.val + device.val + min capsule.val 16)) := by
  have hm := min_val capsule 16#usize
  simp only [show (16#usize : Std.Usize).val = 16 from rfl] at hm
  have hseed : credit.SEED_BYTES.val = 32 := by unfold credit.SEED_BYTES; rfl
  have h32 := seed_fits
  unfold credit.enough
  simp only [max_credit, lift, bind_tc_ok]
  congr 1
  rw [Bool.eq_iff_iff]
  simp only [decide_eq_true_eq, ge_iff_le]
  rw [UScalar.le_equiv, hseed, sat_val, sat_val, hm]
  omega

/-- **A capsule alone never makes a seed.** -/
theorem capsule_alone_is_not_enough (cpu device capsule : Std.Usize)
    (hown : cpu.val + device.val < 16) :
    credit.enough cpu device capsule = ok false := by
  rw [enough_is_the_rule cpu device capsule]
  congr 1; simp only [decide_eq_false_iff_not]; omega

#print axioms NonosExtraction.EntropySeedRule.enough_is_the_rule
#print axioms NonosExtraction.EntropySeedRule.capsule_alone_is_not_enough

end NonosExtraction.EntropySeedRule
