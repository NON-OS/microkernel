/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

The field comparisons of the kernel Ed25519 code (F-11) on the extracted
code of src/crypto/asymmetric/ed25519/field/compare.rs, for limbs within
2^30 of zero, as `FieldTobytesRefinement.lean` takes them.

- `fe_equal_spec`: an answer of `fe_equal` is yes exactly when the two
  elements are equal mod p = 2^255 - 19;
- `fe_is_zero_spec`: an answer of `fe_is_zero` is yes exactly when the
  element is zero mod p;
- `fe_is_odd_spec`: `fe_is_odd` never fails and says yes exactly when the
  element reduced mod p is odd, the sign of x in a point encoding.

The first two hold whatever the compiler fence inside the constant time
comparison does, as `CtCompareRefinement.lean` proves that comparison.
-/

import NonosExtraction.ModCryptoAsymmetricEd25519FieldCompare.Funs
import NonosExtraction.FieldTobytesRefinement
import NonosExtraction.CtCompareRefinement

open Aeneas Aeneas.Std Result
open nonos_m_crypto_asymmetric_ed25519_field_compare

set_option linter.hashCommand false

namespace NonosExtraction.FieldEqual

open NonosExtraction.FieldTobytes (leval P feV Limbs fe_tobytes_spec)

abbrev Fe := crypto.asymmetric.ed25519.field.types.Fe

set_option maxRecDepth 100000 in
theorem tobytes_same (f : Fe) :
    crypto.asymmetric.ed25519.field.tobytes.fe_tobytes f =
      nonos_m_crypto_asymmetric_ed25519_field_tobytes.crypto.asymmetric.ed25519.field.tobytes.fe_tobytes f := by
  rfl

theorem ct_same (a b : Array Std.U8 32#usize) :
    crypto.asymmetric.ed25519.field.compare.ct_eq_32 a b =
      nonos_ct.crypto.util.constant_time.compare.ct_eq_32 a b := by
  rfl

theorem tobytes_spec (f : Fe) (hf : Limbs f) :
    crypto.asymmetric.ed25519.field.tobytes.fe_tobytes f ⦃ s => leval s.val = feV f % P ⦄ := by
  rw [tobytes_same]; exact fe_tobytes_spec f hf

theorem u8_lt (x : Std.U8) : x.val < 256 := by scalar_tac

theorem leval_nonneg : ∀ l : List Std.U8, 0 ≤ leval l
  | [] => by simp [leval]
  | x :: xs => by have := leval_nonneg xs; simp only [leval]; omega

theorem leval_inj : ∀ l m : List Std.U8, l.length = m.length → leval l = leval m → l = m
  | [], [], _, _ => rfl
  | x :: xs, y :: ys, hl, h => by
    simp only [leval] at h
    have := u8_lt x; have := u8_lt y
    have := leval_nonneg xs; have := leval_nonneg ys
    have hx : x.val = y.val := by omega
    have ht : leval xs = leval ys := by omega
    rw [UScalar.eq_of_val_eq hx, leval_inj xs ys (by simpa using hl) ht]

theorem bytes_eq (s t : Array Std.U8 32#usize) : s = t ↔ leval s.val = leval t.val := by
  refine ⟨fun h => by rw [h], fun h => Subtype.ext (leval_inj _ _ (by simp) h)⟩

/-- An answer of `fe_equal` is yes exactly when the elements are equal mod p. -/
theorem fe_equal_spec (a b : Fe) (ha : Limbs a) (hb : Limbs b) (r : Bool)
    (h : crypto.asymmetric.ed25519.field.compare.fe_equal a b = ok r) :
    r = true ↔ feV a % P = feV b % P := by
  obtain ⟨sa, hsa, pa⟩ := WP.spec_imp_exists (tobytes_spec a ha)
  obtain ⟨sb, hsb, pb⟩ := WP.spec_imp_exists (tobytes_spec b hb)
  unfold crypto.asymmetric.ed25519.field.compare.fe_equal at h
  rw [hsa, bind_tc_ok, hsb, bind_tc_ok, ct_same] at h
  rw [NonosExtraction.CtCompare.ct_eq_32_answers_equality sa sb r h, bytes_eq, pa, pb]

/-- An answer of `fe_is_zero` is yes exactly when the element is zero mod p. -/
theorem fe_is_zero_spec (f : Fe) (hf : Limbs f) (r : Bool)
    (h : crypto.asymmetric.ed25519.field.compare.fe_is_zero f = ok r) :
    r = true ↔ feV f % P = 0 := by
  obtain ⟨s, hs, ps⟩ := WP.spec_imp_exists (tobytes_spec f hf)
  unfold crypto.asymmetric.ed25519.field.compare.fe_is_zero at h
  rw [hs, bind_tc_ok, ct_same] at h
  rw [NonosExtraction.CtCompare.ct_eq_32_answers_equality _ _ r h, bytes_eq, ps]
  have : leval (Array.repeat 32#usize 0#u8).val = 0 := by
    simp [Array.repeat, List.replicate, leval]
  rw [this]

/-- `fe_is_odd` says yes exactly when the element reduced mod p is odd. -/
theorem fe_is_odd_spec (f : Fe) (hf : Limbs f) :
    crypto.asymmetric.ed25519.field.compare.fe_is_odd f ⦃ r => r = true ↔ feV f % P % 2 = 1 ⦄ := by
  unfold crypto.asymmetric.ed25519.field.compare.fe_is_odd
  step with tobytes_spec f hf as ⟨s, hs⟩
  obtain ⟨l, hl⟩ := s
  match l, hl with
  | x :: xs, hl =>
    step*
    simp only [List.getElem_cons_zero] at i_post
    rw [i_post] at i1_post1
    simp only [leval] at hs
    have hn := leval_nonneg xs
    have hv : i1.val = x.val % 2 := by
      rw [i1_post1, UScalar.val_and]; exact Nat.and_one_is_mod x.val
    rw [decide_eq_true_iff]
    constructor
    · intro e; rw [e] at hv; simp at hv; omega
    · intro e
      apply UScalar.eq_of_val_eq
      have : x.val % 2 = 1 := by omega
      rw [hv, this]; rfl

#print axioms fe_equal_spec
#print axioms fe_is_zero_spec
#print axioms fe_is_odd_spec

end NonosExtraction.FieldEqual
