/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The loop of `unpack_sig` (MlDsaHint.lean) over the hint counts, and the two
facts the uniqueness rests on:

- rows_counts: the counts of an accepted hint part are the running sums of
  its row lengths;
- rows_bytes: the index bytes of an accepted hint part are its rows, then
  zero bytes.
-/

namespace Formal.Crypto.MlDsaHint

/-- The check of packing.c: `sig[j] <= sig[j - 1]` refuses. -/
def incr : List Nat → Bool
  | a :: b :: t => decide (a < b) && incr (b :: t)
  | _ => true

/-- The loop of `unpack_sig` over the counts `cs`, from the count `k` before. -/
def rows (idx : List Nat) : List Nat → Nat → Option (List (List Nat))
  | [], k => if (idx.drop k).all (· == 0) then some [] else none
  | c :: cs, k =>
    if c < k ∨ idx.length < c then none
    else
      let row := (idx.drop k).take (c - k)
      if incr row then (rows idx cs c).map (row :: ·) else none

/-- The counts that rows of these lengths have, from `k`. -/
def sums : Nat → List Nat → List Nat
  | _, [] => []
  | k, l :: ls => (k + l) :: sums (k + l) ls

theorem rows_counts (idx : List Nat) : ∀ (cs : List Nat) (k : Nat) (r : List (List Nat)),
    rows idx cs k = some r → cs = sums k (r.map List.length)
  | [], k, r, h => by
    simp only [rows] at h
    split at h
    · cases h; rfl
    · contradiction
  | c :: cs, k, r, h => by
    simp only [rows] at h
    split at h
    · contradiction
    · rename_i hc
      split at h
      · cases hr : rows idx cs c with
        | none => simp [hr] at h
        | some r' =>
          simp [hr] at h
          subst h
          have := rows_counts idx cs c r' hr
          simp only [List.map_cons, sums, List.length_take, List.length_drop]
          have e : k + min (c - k) (idx.length - k) = c := by omega
          rw [e, this]
      · contradiction

theorem rows_bytes (idx : List Nat) : ∀ (cs : List Nat) (k : Nat) (r : List (List Nat)),
    rows idx cs k = some r → k ≤ idx.length →
      idx.drop k = r.flatten ++ List.replicate (idx.length - k - r.flatten.length) 0
  | [], k, r, h, _ => by
    simp only [rows] at h
    split at h
    · rename_i hz
      cases h
      simp
      apply List.eq_replicate_iff.mpr
      refine ⟨by simp, ?_⟩
      intro b hb
      have := List.all_eq_true.mp hz b hb
      simpa using this
    · contradiction
  | c :: cs, k, r, h, hk => by
    simp only [rows] at h
    split at h
    · contradiction
    · rename_i hc
      split at h
      · cases hr : rows idx cs c with
        | none => simp [hr] at h
        | some r' =>
          simp [hr] at h
          subst h
          have ih := rows_bytes idx cs c r' hr (by omega)
          have split : idx.drop k = (idx.drop k).take (c - k) ++ idx.drop c := by
            have := List.take_append_drop (c - k) (idx.drop k)
            rw [List.drop_drop] at this
            rw [show k + (c - k) = c by omega] at this
            exact this.symm
          have e : idx.length - c - r'.flatten.length =
              idx.length - k - (((idx.drop k).take (c - k)).length + r'.flatten.length) := by
            simp only [List.length_take, List.length_drop]
            omega
          calc idx.drop k = (idx.drop k).take (c - k) ++ idx.drop c := split
            _ = (idx.drop k).take (c - k) ++
                (r'.flatten ++ List.replicate (idx.length - c - r'.flatten.length) 0) := by rw [ih]
            _ = _ := by rw [e, List.flatten_cons, List.length_append, List.append_assoc]
      · contradiction

end Formal.Crypto.MlDsaHint
