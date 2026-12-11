/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The guards of the ML-DSA-65 verify the kernel runs (F-11, a bounded slice):
`crypto_sign_verify_ctx` of third_party/pqclean/crypto_sign/ml-dsa-65/clean
(sign.c, packing.c, poly.c), called with an empty context by
src/crypto/pqc/ml_dsa_65 (api.rs, verify_stack). A signature is 3309 bytes:
c (48), z (5 x 640 bytes, two 20-bit values per 5 bytes, z = GAMMA1 - u),
the hint (55 + 6, MlDsaHint.lean). Verify refuses another length, a hint
the decoder refuses, and z with a coefficient of norm GAMMA1 - BETA or more,
then accepts only when c equals the hash of mu and the rebuilt w1.

- unpack_inj, zdec_inj (MlDsaVerify/Z.lean): the z bytes are rebuilt from the z values;
- chk_iff (MlDsaVerify/Z.lean): the norm check on z = GAMMA1 - u is BETA < u < 2 GAMMA1 - BETA;
- accepted_parts, accepted_z: an accepted signature is 3309 bytes, its hint
  decodes, each z value u has BETA < u < 2 GAMMA1 - BETA, and c is the hash;
- one_encoding: two accepted signatures with the same c, z and hint are the
  same bytes (no second encoding of one signature);
- a_signature_is_accepted (MlDsaVerify/Accepted.lean): the statements are not empty.

Out of scope (the row stays partial): that the C is this model; the NTT, the
matrix expansion, the rounding, the hint use and SHAKE256 (`w1hash` is a
parameter); the public key decoding; EUF-CMA of ML-DSA-65 itself.
-/
import Formal.Crypto.MlDsaHint
import Formal.Crypto.MlDsaVerify.Z

namespace Formal.Crypto.MlDsaVerify
open Formal.Crypto.MlDsaHint

variable (w1hash : List Nat → List Nat → List Nat → List (List Nat) → List Nat → List Nat)

/-- `crypto_sign_verify_ctx` with an empty context: `w1hash pk msg z h c` is
the hash of mu and the w1 that z, the hint and c rebuild. -/
def verify (pk msg sig : List Nat) : Bool :=
  if sig.length ≠ 3309 then false
  else
    let c := sig.take 48
    let z := zdec ((sig.drop 48).take 3200)
    match rows ((sig.drop 3248).take 55) (sig.drop 3303) 0 with
    | none => false
    | some h => z.all chk && c == w1hash pk msg z h c

variable {w1hash}

theorem accepted_parts {pk msg sig : List Nat} (a : verify w1hash pk msg sig = true) :
    sig.length = 3309 ∧ ∃ h, rows ((sig.drop 3248).take 55) (sig.drop 3303) 0 = some h ∧
      (∀ u ∈ zdec ((sig.drop 48).take 3200), chk u = true) ∧
      sig.take 48 = w1hash pk msg (zdec ((sig.drop 48).take 3200)) h (sig.take 48) := by
  unfold verify at a
  split at a
  · contradiction
  · rename_i hl
    refine ⟨by omega, ?_⟩
    split at a
    · contradiction
    · rename_i h hh
      simp at a
      exact ⟨h, hh, a.1, a.2⟩

theorem accepted_z {pk msg sig : List Nat} (a : verify w1hash pk msg sig = true) :
    ∀ u ∈ zdec ((sig.drop 48).take 3200), 196 < u ∧ u < 2 ^ 20 - 196 := by
  obtain ⟨_, _, _, hz, _⟩ := accepted_parts a
  exact fun u hu => (chk_iff u).mp (hz u hu)

theorem one_encoding {pk msg sig sig' : List Nat} {h : List (List Nat)} (hb : Bytes sig) (hb' : Bytes sig')
    (a : verify w1hash pk msg sig = true) (a' : verify w1hash pk msg sig' = true)
    (hh : rows ((sig.drop 3248).take 55) (sig.drop 3303) 0 = some h)
    (hh' : rows ((sig'.drop 3248).take 55) (sig'.drop 3303) 0 = some h)
    (ec : sig.take 48 = sig'.take 48)
    (ez : zdec ((sig.drop 48).take 3200) = zdec ((sig'.drop 48).take 3200)) : sig = sig' := by
  have l := (accepted_parts a).1
  have l' := (accepted_parts a').1
  have sub : ∀ (s : List Nat), Bytes s → ∀ i n, Bytes ((s.drop i).take n) :=
    fun s hs i n x hx => hs x (List.mem_of_mem_drop (List.mem_of_mem_take hx))
  have zb := zdec_inj 640 _ _ (by simp only [List.length_take, List.length_drop, l]; decide)
    (by simp only [List.length_take, List.length_drop, l']; decide) (sub sig hb 48 3200) (sub sig' hb' 48 3200) ez
  obtain ⟨hi, hc⟩ := hint_unique (by simp [l, l']) hh hh'
  have split : ∀ s : List Nat, s = s.take 48 ++ ((s.drop 48).take 3200 ++ ((s.drop 3248).take 55 ++ s.drop 3303)) := by
    intro s
    have d1 : s.drop 3303 = (s.drop 3248).drop 55 := by simp [List.drop_drop]
    have d2 : s.drop 3248 = (s.drop 48).drop 3200 := by simp [List.drop_drop]
    rw [d1, List.take_append_drop, d2, List.take_append_drop, List.take_append_drop]
  rw [split sig, split sig', ec, zb, hi, hc]

end Formal.Crypto.MlDsaVerify
