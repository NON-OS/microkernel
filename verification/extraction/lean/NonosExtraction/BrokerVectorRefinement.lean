/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The vector pool of the interrupt broker, on the extracted code of
`src/arch/x86_64/interrupt/broker/vectors.rs`.

The broker hands capsules vectors from a pool of 64, 0x81 to 0xC0: above the
system-call vector 0x80 and below the local vectors of the APIC. The theorem:
`vector_of` gives slot `s` the vector 0x81 + `s` for each of the 64 slots, so
every vector it hands out is inside the pool, and refuses any other slot. It
never fails.
-/

import NonosExtraction.ModArchX8664InterruptBrokerVectors.Funs

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_interrupt_broker_vectors

set_option linter.hashCommand false

namespace NonosExtraction.BrokerVector

private theorem usize_wide : 8 ≤ UScalarTy.Usize.numBits := by
  simp only [UScalarTy.numBits]; cases System.Platform.numBits_eq <;> simp [*]

private theorem count :
    ∃ c : Std.Usize, arch.x86_64.interrupt.broker.vectors.BROKER_VEC_COUNT = ok c ∧
      c.val = 64 := by
  have hmax : arch.x86_64.interrupt.broker.vectors.BROKER_VEC_MAX.val = 192 := by
    unfold arch.x86_64.interrupt.broker.vectors.BROKER_VEC_MAX; rfl
  have hmin : arch.x86_64.interrupt.broker.vectors.BROKER_VEC_MIN.val = 129 := by
    unfold arch.x86_64.interrupt.broker.vectors.BROKER_VEC_MIN; rfl
  obtain ⟨d, hd, hdv, -⟩ := WP.spec_imp_exists
    (UScalar.sub_spec (x := arch.x86_64.interrupt.broker.vectors.BROKER_VEC_MAX)
      (y := arch.x86_64.interrupt.broker.vectors.BROKER_VEC_MIN) (by rw [hmax, hmin]; decide))
  obtain ⟨e, he, hev⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := d) (y := 1#u8)
      (by rw [UScalar.max_UScalarTy_U8_eq, U8.max_eq, hdv, hmax, hmin]; decide))
  refine ⟨UScalar.cast .Usize e, ?_, ?_⟩
  · unfold arch.x86_64.interrupt.broker.vectors.BROKER_VEC_COUNT
    simp only [hd, he, bind_tc_ok]
  · rw [UScalar.cast_val_eq, hev, hdv, hmax, hmin]
    have : (64 : Nat) < 2 ^ UScalarTy.Usize.numBits :=
      lt_of_lt_of_le (by decide) (Nat.pow_le_pow_right (by decide) usize_wide)
    simp only [show (1#u8 : Std.U8).val = 1 from rfl]
    exact Nat.mod_eq_of_lt this

/-- **Each of the 64 slots gets its vector in the pool; no other slot does.** -/
theorem vector_of_is_in_the_pool (slot : Std.Usize) :
    ∃ o, arch.x86_64.interrupt.broker.vectors.vector_of slot = ok o ∧
      (slot.val < 64 → ∃ v, o = some v ∧ v.val = 129 + slot.val ∧ 129 ≤ v.val ∧ v.val ≤ 192) ∧
      (64 ≤ slot.val → o = none) := by
  obtain ⟨c, hc, hcv⟩ := count
  have hmin : arch.x86_64.interrupt.broker.vectors.BROKER_VEC_MIN.val = 129 := by
    unfold arch.x86_64.interrupt.broker.vectors.BROKER_VEC_MIN; rfl
  unfold arch.x86_64.interrupt.broker.vectors.vector_of
  simp only [hc, bind_tc_ok, lift]
  by_cases hs : slot < c
  · have hsv : slot.val < 64 := by rw [← hcv]; exact (UScalar.lt_equiv slot c).1 hs
    have hcast : (UScalar.cast .U8 slot).val = slot.val := by
      rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt; simp [UScalarTy.numBits]; omega
    obtain ⟨v, hv, hvv⟩ := WP.spec_imp_exists
      (UScalar.add_spec (x := arch.x86_64.interrupt.broker.vectors.BROKER_VEC_MIN)
        (y := UScalar.cast .U8 slot)
        (by rw [UScalar.max_UScalarTy_U8_eq, U8.max_eq, hmin, hcast]; omega))
    rw [hmin, hcast] at hvv
    refine ⟨some v, by simp only [hs, if_true, hv, bind_tc_ok], fun _ => ⟨v, rfl, hvv, ?_, ?_⟩,
      fun h => absurd hsv (by omega)⟩ <;> omega
  · have hsv : ¬ slot.val < 64 := by rw [← hcv]; exact fun e => hs ((UScalar.lt_equiv slot c).2 e)
    exact ⟨none, by simp only [hs, if_false], fun h => absurd h hsv, fun _ => rfl⟩

#print axioms NonosExtraction.BrokerVector.vector_of_is_in_the_pool

end NonosExtraction.BrokerVector
