/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The guards of the kernel Ed25519 verifier (F-11, a bounded slice):
src/crypto/asymmetric/ed25519/signature.rs (`verify`) and scalar/ops.rs
(`sc_ge`). `verify` refuses S at or above the group order L (`sc_ge` against
the bytes of L), decodes A and R, refuses either one of small order
(`ge_has_large_order`), and accepts only when the canonical encodings of
[S]B and R + [k]A are equal, k the hash of the R bytes, A and the message
reduced mod L: the cofactorless equation.

The curve is not modelled: the points, their decoding, the large-order test,
the scalar multiples, the sum and the encoding are parameters. What they
must satisfy is stated where it is used, as named hypotheses: the base point
has order L, and the encoding is one to one on points.

- scGe_iff (Ed25519Verify/Scalar.lean): the borrow loop of `sc_ge` over 32 little-endian bytes is the
  integer comparison `le b ≤ le a`;
- accepted_s_lt_l: an accepted signature has S < L;
- accepted_large_order: A and R of an accepted signature are of large order;
- accepted_equation: it satisfies [S]B = R + [k]A, as encodings, no cofactor;
- one_s: for one R, one key and one message, at most one S is accepted (no
  malleability of S);
- a_signature_is_accepted: the statements are not empty.

Out of scope (the row stays partial): that the Rust `verify` is this model
(`sc_ge` and L are, in verification/extraction ScGeRefinement.lean and
ScalarLRefinement.lean); the field
and curve arithmetic, the decoder (which reduces y mod p and does not refuse
non-canonical encodings) and the hash; ML-DSA-65.
-/
import Formal.Crypto.Ed25519Verify.Scalar

namespace Formal.Crypto.Ed25519Verify

variable {G : Type} (decode : List Nat → Option G) (large : G → Bool) (base : Nat → G)
  (smul : G → Nat → G) (add : G → G → G) (pack : G → List Nat) (hashK : List Nat → List Nat → Nat → Nat)

/-- `verify` of signature.rs: public key `pk`, message `msg`, signature (R, S). -/
def verify (pk : List Nat) (msg : Nat) (r s : List Nat) : Bool :=
  if scGe s Lbytes then false
  else
    match decode pk, decode r with
    | some a, some rp =>
      large a && large rp && pack (base (le s)) == pack (add rp (smul a (hashK r pk msg)))
    | _, _ => false

variable {decode large base smul add pack hashK}

theorem accepted_s_lt_l {pk r s : List Nat} {msg : Nat} (hs : s.length = 32) (hsb : Bytes s)
    (h : verify decode large base smul add pack hashK pk msg r s = true) : le s < L := by
  unfold verify at h
  by_cases g : scGe s Lbytes = true
  · simp [g] at h
  · have hn : ¬ le Lbytes ≤ le s := fun hle => g ((scGe_iff s Lbytes (by simp [hs, Lbytes]) hsb Lbytes_bytes).mpr hle)
    rw [le_Lbytes] at hn
    omega

theorem accepted_parts {pk r s : List Nat} {msg : Nat}
    (h : verify decode large base smul add pack hashK pk msg r s = true) :
    ∃ a rp, decode pk = some a ∧ decode r = some rp ∧ large a = true ∧ large rp = true ∧
      pack (base (le s)) = pack (add rp (smul a (hashK r pk msg))) := by
  unfold verify at h
  split at h
  · contradiction
  · split at h
    · rename_i a rp ha hr
      simp at h
      exact ⟨a, rp, ha, hr, h.1.1, h.1.2, h.2⟩
    · contradiction

theorem accepted_large_order {pk r s : List Nat} {msg : Nat}
    (h : verify decode large base smul add pack hashK pk msg r s = true) :
    ∃ a rp, decode pk = some a ∧ decode r = some rp ∧ large a = true ∧ large rp = true :=
  let ⟨a, rp, ha, hr, la, lr, _⟩ := accepted_parts h
  ⟨a, rp, ha, hr, la, lr⟩

theorem accepted_equation {pk r s : List Nat} {msg : Nat}
    (h : verify decode large base smul add pack hashK pk msg r s = true) :
    ∃ a rp, decode pk = some a ∧ decode r = some rp ∧
      pack (base (le s)) = pack (add rp (smul a (hashK r pk msg))) :=
  let ⟨a, rp, ha, hr, _, _, e⟩ := accepted_parts h
  ⟨a, rp, ha, hr, e⟩

/-- **No malleability of S.** With the base point of order L (multiples equal
exactly when the scalars agree mod L) and the encoding one to one on points,
one R, one key and one message allow at most one accepted S. -/
theorem one_s (order : ∀ x y, base x = base y → x % L = y % L) (packInj : ∀ p q, pack p = pack q → p = q)
    {pk r s s' : List Nat} {msg : Nat} (hs : s.length = 32) (hs' : s'.length = 32) (hb : Bytes s) (hb' : Bytes s')
    (h : verify decode large base smul add pack hashK pk msg r s = true)
    (h' : verify decode large base smul add pack hashK pk msg r s' = true) : le s = le s' := by
  obtain ⟨a, rp, ha, hr, e⟩ := accepted_equation h
  obtain ⟨a', rp', ha', hr', e'⟩ := accepted_equation h'
  rw [ha] at ha'
  rw [hr] at hr'
  cases ha'
  cases hr'
  have hb2 := order _ _ (packInj _ _ (e.trans e'.symm))
  have l1 := accepted_s_lt_l hs hb h
  have l2 := accepted_s_lt_l hs' hb' h'
  rw [Nat.mod_eq_of_lt l1, Nat.mod_eq_of_lt l2] at hb2
  exact hb2

/-- Not empty: in a model with every point large and one encoding, the
honest form is accepted. -/
theorem a_signature_is_accepted :
    ∃ (decode : List Nat → Option Nat) (large : Nat → Bool) (base : Nat → Nat) (smul : Nat → Nat → Nat)
      (add : Nat → Nat → Nat) (pack : Nat → List Nat) (hashK : List Nat → List Nat → Nat → Nat),
      verify decode large base smul add pack hashK [] 0 [] (List.replicate 32 0) = true := by
  refine ⟨fun _ => some 0, fun _ => true, fun _ => 0, fun _ _ => 0, fun _ _ => 0, fun _ => [], fun _ _ _ => 0, ?_⟩
  simp [verify, scGe, borrow, Lbytes]

end Formal.Crypto.Ed25519Verify
