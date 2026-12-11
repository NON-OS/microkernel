/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

When an MMIO mapping is write-combined, on the extracted code of
`src/hardware/broker/mmio/cache.rs`.

Write-combining lets the CPU merge and reorder stores, and speculatively read,
which is wrong for registers whose reads have side effects. The theorem: when
`cache_for` gives write-combining, the capsule asked for it (MAP_WC), asked for
no unknown flag, the BAR is prefetchable, the pages lie inside the BAR without
wrapping, and the PAT is ready for write-combining. In every other case the
mapping is uncached or refused.
-/

import NonosExtraction.ModHardwareBrokerMmioCache.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_mmio_cache

set_option linter.hashCommand false

namespace NonosExtraction.MmioCacheRule

/-- **Write-combining only for a prefetchable BAR, inside it, when asked and ready.** -/
theorem write_combined_only_when_safe (flags : Std.U32) (base size : Std.U64) (bf : Std.U8)
    (start bytes : Std.U64) (wc : Bool)
    (h : hardware.broker.mmio.cache.cache_for flags (base, size, bf) (start, bytes) wc =
      ok (.Ok .WriteCombined)) :
    flags.val = 1 ∧ bf.val % 2 = 1 ∧ base.val ≤ start.val ∧
      start.val + bytes.val ≤ base.val + size.val ∧ wc = true := by
  have hmw : hardware.broker.mmio.cache.MAP_WC = ok 1#u32 := by
    unfold hardware.broker.mmio.cache.MAP_WC; rfl
  have hpf : hardware.broker.mmio.cache.PREFETCH = ok 1#u8 := by
    unfold hardware.broker.mmio.cache.PREFETCH; rfl
  have hk : ∀ f : Std.U32, hardware.broker.mmio.cache.known f =
      ok (decide (f &&& ~~~1#u32 = 0#u32)) := by
    intro f
    unfold hardware.broker.mmio.cache.known
    simp only [hardware.broker.mmio.cache.FLAGS_KNOWN, hmw, lift, bind_tc_ok]
  unfold hardware.broker.mmio.cache.cache_for at h
  simp only [hk, hmw, hpf, lift, bind_tc_ok] at h
  have h' : (if decide (flags &&& ~~~1#u32 = 0#u32) = true then
      (if flags &&& 1#u32 = 0#u32 then
        (ok (.Ok .Uncached) : Result (core.result.Result hardware.broker.mmio.cache.Cache
          hardware.broker.mmio.cache.Refused))
      else if bf &&& 1#u8 = 0#u8 then ok (.Err .NotPrefetchable)
      else do
        let inside ← (match U64.checked_add start bytes with
          | none => ok false
          | some end1 =>
            match U64.checked_add base size with
            | none => ok false
            | some top => if base ≤ start then ok (decide (end1 ≤ top)) else ok false)
        if inside = true then
          (if wc = true then ok (.Ok .WriteCombined) else ok (.Ok .Uncached))
        else ok (.Err .PastBar))
    else ok (.Err .Unknown)) = ok (.Ok .WriteCombined) := h
  clear h
  by_cases k : flags &&& ~~~1#u32 = 0#u32
  · rw [if_pos (decide_eq_true k)] at h'
    by_cases w : flags &&& 1#u32 = 0#u32
    · rw [if_pos w] at h'; cases h'
    · rw [if_neg w] at h'
      by_cases p : bf &&& 1#u8 = 0#u8
      · rw [if_pos p] at h'; cases h'
      · rw [if_neg p] at h'
        have hs := U64.checked_add_bv_spec start bytes
        have ht := U64.checked_add_bv_spec base size
        cases e1 : U64.checked_add start bytes with
        | none => rw [e1] at h'; simp at h'
        | some en =>
          cases e2 : U64.checked_add base size with
          | none => rw [e1, e2] at h'; simp at h'
          | some tp =>
            rw [e1] at hs; rw [e2] at ht
            rw [e1, e2] at h'
            by_cases c : base ≤ start
            · by_cases d : en ≤ tp
              · simp only [c, d, if_true, decide_true, bind_tc_ok] at h'
                cases wc
                · simp at h'
                · refine ⟨?_, ?_, (UScalar.le_equiv _ _).1 c, ?_, rfl⟩
                  · have h1 : flags.val % 2 = 1 := by
                      have : (flags &&& 1#u32).val ≠ 0 := fun e => w (UScalar.eq_of_val_eq e)
                      rw [Bits.land_low_mask flags _ 1 rfl] at this; omega
                    have h2 : flags.val / 2 = 0 := by
                      apply Nat.eq_of_testBit_eq; intro j
                      rw [Nat.zero_testBit, Nat.testBit_div_two]
                      by_cases hj : j + 1 < 32
                      · have := congrArg (fun x : Std.U32 => x.val.testBit (j + 1)) k
                        simp only [UScalar.val_and, Nat.testBit_and, Bits.testBit_val_not,
                          show (1#u32 : Std.U32).val = 2 ^ 0 from rfl, Nat.testBit_two_pow] at this
                        simpa [hj, UScalarTy.numBits] using this
                      · exact Bits.testBit_val_high flags (j + 1)
                          (by simp [UScalarTy.numBits]; omega)
                    omega
                  · have : (bf &&& 1#u8).val ≠ 0 := fun e => p (UScalar.eq_of_val_eq e)
                    rw [Bits.land_low_mask bf _ 1 rfl] at this; omega
                  · have := (UScalar.le_equiv _ _).1 d
                    obtain ⟨-, hs2, -⟩ := hs; obtain ⟨-, ht2, -⟩ := ht
                    omega
              · simp [c, d] at h'
            · simp [c] at h'
  · rw [if_neg (fun e => k (of_decide_eq_true e))] at h'; cases h'

#print axioms NonosExtraction.MmioCacheRule.write_combined_only_when_safe

end NonosExtraction.MmioCacheRule
