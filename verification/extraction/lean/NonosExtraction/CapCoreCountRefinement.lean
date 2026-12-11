/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The walk of How much fuel revoke gets, on the extracted code of
`src/capabilities/core/revoke.rs`: `slot_count` is the number of slots in all
tables (`slot_count_val`), and the walk starts with twice that plus two
(`walk_fuel`), whenever that fits in a `usize`.
-/

import NonosExtraction.CapCoreLeafStepRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The number of slots in all tables. -/
def total (t : Tables) : Nat := (t.val.map (fun T => T.slots.length)).sum

theorem sat_add_val (x y : Std.Usize) (h : x.val + y.val ≤ Usize.max) :
    (core.num.Usize.saturating_add x y).val = x.val + y.val := by
  simp only [core.num.Usize.saturating_add, UScalar.saturating_add]
  have ex : x.val = x.bv.toNat := rfl
  have ey : y.val = y.bv.toNat := rfl
  have hm : Usize.max = UScalar.max UScalarTy.Usize := by
    simp [Usize.max, UScalar.max, UScalarTy.numBits, Usize.numBits]
  have hmax : UScalar.max UScalarTy.Usize = 2 ^ UScalarTy.Usize.numBits - 1 := by simp [UScalar.max]
  have hp : 0 < 2 ^ UScalarTy.Usize.numBits := by positivity
  have hb : UScalarTy.Usize.numBits = System.Platform.numBits := by simp [UScalarTy.numBits]
  simp only [UScalar.val, BitVec.toNat_ofNat]
  rw [ex, ey] at h
  generalize x.bv.toNat = a at *
  generalize y.bv.toNat = b at *
  rw [hb] at hmax hp ⊢
  rw [Nat.min_eq_right (by omega), Nat.mod_eq_of_lt (by omega)]

theorem sat_mul_val (x y : Std.Usize) (h : x.val * y.val ≤ Usize.max) :
    (NonosExtraction.Std.satMul x y).val = x.val * y.val := by
  simp only [NonosExtraction.Std.satMul]
  have ex : x.val = x.bv.toNat := rfl
  have ey : y.val = y.bv.toNat := rfl
  have hm : Usize.max = UScalar.max UScalarTy.Usize := by
    simp [Usize.max, UScalar.max, UScalarTy.numBits, Usize.numBits]
  have hmax : UScalar.max UScalarTy.Usize = 2 ^ UScalarTy.Usize.numBits - 1 := by simp [UScalar.max]
  have hp : 0 < 2 ^ UScalarTy.Usize.numBits := by positivity
  have hb : UScalarTy.Usize.numBits = System.Platform.numBits := by simp [UScalarTy.numBits]
  simp only [UScalar.val, BitVec.toNat_ofNat]
  rw [ex, ey] at h
  generalize x.bv.toNat = a at *
  generalize y.bv.toNat = b at *
  rw [hb] at hmax hp ⊢
  rw [Nat.min_eq_right (by omega), Nat.mod_eq_of_lt (by omega)]

/-- The slots of the first `i` tables. -/
def pre (t : Tables) (i : Nat) : Nat := ((t.val.map (fun T => T.slots.length)).take i).sum

theorem prefix_succ (t : Tables) (i : Nat) (hi : i < t.length) :
    pre t (i + 1) = pre t i + (t.val[i]).slots.length := by
  unfold pre
  rw [List.take_add_one, List.sum_append]
  simp [hi]

theorem prefix_le (t : Tables) (i : Nat) : pre t i ≤ total t := by
  unfold pre total
  have h := congrArg List.sum (List.take_append_drop i (t.val.map (fun T => T.slots.length)))
  rw [List.sum_append] at h
  omega

/-- **`slot_count` is the number of slots**, whenever that fits. -/
theorem slot_count_val (t : Tables) (h : total t ≤ Usize.max) :
    capabilities.core.revoke.slot_count t ⦃ r => r.val = total t ⦄ := by
  unfold capabilities.core.revoke.slot_count capabilities.core.revoke.slot_count_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Std.Usize × Std.Usize) => t.length - st.2.val)
    (inv := fun (st : Std.Usize × Std.Usize) => st.2.val ≤ t.length ∧
      st.1.val = pre t st.2.val)
  · rintro ⟨n, i⟩ ⟨hi, hn⟩
    simp only at hi hn
    dsimp only
    unfold capabilities.core.revoke.slot_count_loop.body
    simp only [lift, bind_tc_ok]
    step*
    · have hil : i.val < t.length := by scalar_tac
      have hs := prefix_succ t i.val hil
      have hle := prefix_le t (i.val + 1)
      refine ⟨by scalar_tac, ?_, by scalar_tac⟩
      rw [sat_add_val _ _ (by simp_all; omega)]
      simp_all
    · have he : i.val = t.length := by scalar_tac
      rw [hn, he]; unfold pre total; rw [List.take_of_length_le (by simp)]
  · simp [pre]

/-- **The walk fuel is twice the slots plus two**, whenever that fits. -/
theorem walk_fuel (t : Tables) (a : SlotRef) (h : 2 * total t + 2 ≤ Usize.max)
    (P : Bool × Tables → Prop)
    (hl : ∀ slots fuel : Std.Usize, slots.val = total t → fuel.val = 2 * total t + 2 →
      capabilities.core.revoke.walk_loop t a slots fuel a true false ⦃ r => P r ⦄) :
    capabilities.core.revoke.walk t a ⦃ r => P r ⦄ := by
  unfold capabilities.core.revoke.walk
  step with slot_count_val t (by omega)
  simp only [core.num.Usize.saturating_mul, lift, bind_tc_ok]
  apply hl
  · assumption
  · rw [sat_add_val _ _ (by rw [sat_mul_val _ _ (by simp; omega)]; simp; omega),
      sat_mul_val _ _ (by simp; omega)]
    simp_all; omega

end NonosExtraction.CapCoreView
