/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


The scalar guard of the kernel Ed25519 verifier (F-11) on the extracted code
of src/crypto/asymmetric/ed25519/scalar/ops.rs: `sc_ge` is the model `scGe`
of formal/Formal/Crypto/Ed25519Verify/Scalar.lean.

- `sc_ge_refines`: the extracted `sc_ge` never fails and is `scGe`;
- `sc_ge_iff`: it says yes exactly when `le b ≤ le a`, the bytes read as
  little-endian numbers;
- `sc_ge_below_l`: against the bytes of L it says no exactly for S < L, the
  guard `verify` in signature.rs runs before any curve arithmetic.

What these do not say: that `verify` calls it (signature.rs is not
extracted); the curve, the decoder and the hash.
-/

import NonosExtraction.ScGeLoopRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_crypto_asymmetric_ed25519_scalar_ops

set_option linter.hashCommand false

namespace NonosExtraction.ScGe

open Formal.Crypto.Ed25519Verify

theorem sc_ge_refines (a b : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.scalar.ops.sc_ge a b ⦃ r => r = scGe (nums a) (nums b) ⦄ := by
  unfold crypto.asymmetric.ed25519.scalar.ops.sc_ge
  have h0 : Inv a b ({ start := 0#usize, «end» := 32#usize }, 0#i32) := by
    refine ⟨rfl, by decide, Or.inl rfl, ?_⟩
    simp
  step with sc_ge_loop_refines a b _ h0 as ⟨r, hr⟩
  simp only [scGe]
  have e : (r = 0#i32) ↔ r.val = 0 := ⟨fun h => by rw [h]; rfl, fun h => IScalar.eq_of_val_eq h⟩
  by_cases hz : r.val = 0
  · have : borrow (nums a) (nums b) 0 = 0 := by omega
    simp [e.mpr hz, this]
  · have : borrow (nums a) (nums b) 0 ≠ 0 := by omega
    have hn : ¬ r = 0#i32 := fun h => hz (e.mp h)
    simp [hn, this]

/-- An `sc_ge` that answers yes compares the numbers, as the model does. -/
theorem sc_ge_iff (a b : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.scalar.ops.sc_ge a b ⦃ r => r = true ↔ le (nums b) ≤ le (nums a) ⦄ := by
  step with sc_ge_refines a b as ⟨r, hr⟩
  rw [hr]
  exact scGe_iff _ _ (by simp [nums]) (fun x hx => by
      simp only [nums, List.mem_map] at hx; obtain ⟨y, _, rfl⟩ := hx; exact y.hBounds)
    (fun x hx => by
      simp only [nums, List.mem_map] at hx; obtain ⟨y, _, rfl⟩ := hx; exact y.hBounds)

/-- The guard of `verify`: against the bytes of L (`ScalarLRefinement.lean`
    proves the Rust `L` holds them), `sc_ge` says no exactly for S < L. -/
theorem sc_ge_below_l (s l : Array Std.U8 32#usize) (hl : nums l = Lbytes) :
    crypto.asymmetric.ed25519.scalar.ops.sc_ge s l ⦃ r => r = false ↔ le (nums s) < L ⦄ := by
  step with sc_ge_iff s l as ⟨r, hr⟩
  rw [hl, le_Lbytes] at hr
  cases r <;> simp_all

#print axioms sc_ge_refines
#print axioms sc_ge_iff
#print axioms sc_ge_below_l

end NonosExtraction.ScGe
