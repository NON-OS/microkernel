/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The hint decoder of ML-DSA-65 (F-11, a bounded slice): `unpack_sig` of
third_party/pqclean/crypto_sign/ml-dsa-65/clean/packing.c, the code the
kernel verify calls (src/crypto/pqc/ml_dsa_65, on its own stack). The hint
part of a signature is OMEGA = 55 index bytes, then K = 6 running counts.
Row i holds the indices between count i - 1 and count i; the decoder refuses
a count below the one before or above OMEGA, a row not strictly increasing,
and a nonzero index byte past the last count.

- rows_counts, rows_bytes (MlDsaHint/Rows.lean): an accepted hint part is rebuilt from its rows;
- hint_unique: two accepted hint parts with the same rows are the same bytes
  (one encoding per hint, the strong unforgeability guard of the comments);
- rows_total: the rows hold at most OMEGA indices in all;
- rows_incr: each row is strictly increasing.
-/
import Formal.Crypto.MlDsaHint.Rows

namespace Formal.Crypto.MlDsaHint

theorem hint_unique {idx idx' cs cs' : List Nat} {r : List (List Nat)} (hl : idx.length = idx'.length)
    (h : rows idx cs 0 = some r) (h' : rows idx' cs' 0 = some r) : idx = idx' ∧ cs = cs' := by
  have a := rows_bytes idx cs 0 r h (by omega)
  have b := rows_bytes idx' cs' 0 r h' (by omega)
  simp only [List.drop_zero] at a b
  refine ⟨?_, (rows_counts idx cs 0 r h).trans (rows_counts idx' cs' 0 r h').symm⟩
  rw [a, b, hl]

theorem rows_total {idx cs : List Nat} {r : List (List Nat)} (h : rows idx cs 0 = some r) :
    r.flatten.length ≤ idx.length := by
  have := congrArg List.length (rows_bytes idx cs 0 r h (by omega))
  simp only [List.drop_zero, List.length_append, List.length_replicate] at this
  omega

theorem rows_incr (idx : List Nat) : ∀ (cs : List Nat) (k : Nat) (r : List (List Nat)),
    rows idx cs k = some r → ∀ row ∈ r, incr row = true
  | [], k, r, h => by
    simp only [rows] at h
    split at h
    · cases h; simp
    · contradiction
  | c :: cs, k, r, h => by
    simp only [rows] at h
    split at h
    · contradiction
    · split at h
      · rename_i hi
        cases hr : rows idx cs c with
        | none => simp [hr] at h
        | some r' =>
          simp [hr] at h
          subst h
          intro row hrow
          simp at hrow
          rcases hrow with rfl | hrow
          · exact hi
          · exact rows_incr idx cs c r' hr row hrow
      · contradiction

end Formal.Crypto.MlDsaHint
