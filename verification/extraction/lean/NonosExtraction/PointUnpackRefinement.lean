/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The point decoder of the kernel Ed25519 verifier (F-11, NKA-2026-169) on
the extracted code of src/crypto/asymmetric/ed25519/point/pack.rs, which
now extracts whole, with the field arithmetic it calls.

- `below_p_same`: the `below_p` the pack crate carries is the one
  `PointCanonRefinement.lean` proves;
- `ge_unpack_refuses_above_p`: `ge_unpack` returns no point for an encoding
  whose 255-bit y is p or above, before any field arithmetic.

What these do not say: that `ge_unpack` never fails on the encodings it
takes (the bounds of the field multiply), the square root, and the refusal
of x = 0 with the sign bit set.
-/

import NonosExtraction.ModCryptoAsymmetricEd25519PointPack.Funs
import NonosExtraction.PointCanonRefinement

open Aeneas Aeneas.Std Result ControlFlow

set_option linter.hashCommand false

namespace NonosExtraction.PointUnpack

open Formal.Crypto.Ed25519Verify NonosExtraction.PointCanon

/-- The copy of `below_p` the pack crate carries is the one
    `PointCanonRefinement.lean` proves. -/
theorem below_p_same (s : Array Std.U8 32#usize) :
    nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.canon.below_p s =
      nonos_m_crypto_asymmetric_ed25519_point_canon.crypto.asymmetric.ed25519.point.canon.below_p s := by
  rfl

/-- `ge_unpack` refuses, and decodes nothing of, an encoding whose 255-bit
    y is p or above: the NKA-2026-169 rule that y be canonical. -/
theorem ge_unpack_refuses_above_p (s : Array Std.U8 32#usize)
    (h : P ≤ le (nums s) % 2 ^ 255) :
    nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.pack.ge_unpack s
      ⦃ r => r = none ⦄ := by
  unfold nonos_m_crypto_asymmetric_ed25519_point_pack.crypto.asymmetric.ed25519.point.pack.ge_unpack
  rw [below_p_same]
  step with below_p_spec s as ⟨b, hb⟩
  have : b = false := by cases b <;> simp_all; omega
  simp [this]

#print axioms below_p_same
#print axioms ge_unpack_refuses_above_p

end NonosExtraction.PointUnpack
