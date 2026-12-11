/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The cap schedule as the EVM evaluates it. The contract reads the clock from
`block.timestamp` and computes `d = (block.timestamp - genesis) // YEAR`,
then `cap_start << d` when `cap_start <= cap_ceiling >> d`, else
`cap_ceiling`. `cap_start` (at least 1) and `cap_ceiling` are immutables
fixed by the deployer at construction. In the EVM a shift by 256 or more
gives zero, which is `x / 2^d` for every `x < 2^256`, so the Nat model
below is exact. The left shift runs only when its result fits, so it never
truncates, and the cap saturates at the ceiling.
-/

import Formal.Nox.Solvency

namespace Formal.Nox

/-- `x >> d` in the EVM, for every shift amount. -/
def shr (x d : Nat) : Nat := if d < 256 then x / 2 ^ d else 0

/-- The right shift of the EVM is division by `2^d` for every word, whatever `d`. -/
theorem shr_eq_div (x d : Nat) (hx : x < 2 ^ 256) : shr x d = x / 2 ^ d := by
  unfold shr
  split
  · rfl
  · rename_i h
    have : 2 ^ 256 ≤ 2 ^ d := Nat.pow_le_pow_right (by decide) (by omega)
    exact (Nat.div_eq_of_lt (by omega)).symm

/-- When the contract takes the shift branch, the true product fits in a
word: `cap_start << d` loses no bit. -/
theorem shl_fits (P : Params) (d : Nat) (hmax : P.capMax < 2 ^ 256)
    (h : P.cap0 ≤ shr P.capMax d) : P.cap0 * 2 ^ d < 2 ^ 256 := by
  rw [shr_eq_div _ _ hmax] at h
  have := (Nat.le_div_iff_mul_le (Nat.pos_pow_of_pos d (by decide))).mp h
  omega

/-- The cap never exceeds the ceiling, so it is always a word. -/
theorem capAt_le_ceiling (P : Params) (t : Nat) : capAt P t ≤ P.capMax :=
  Nat.min_le_left _ _

/-- The cap saturates: from the first year in which the doubled start
would pass the ceiling, the cap is the ceiling, at every later time. -/
theorem capAt_saturates (P : Params) (t : Nat)
    (h : P.capMax < P.cap0 * 2 ^ ((t - P.genesis) / YEAR)) :
    ∀ t', t ≤ t' → capAt P t' = P.capMax := by
  intro t' ht
  have hd : (t - P.genesis) / YEAR ≤ (t' - P.genesis) / YEAR := by unfold YEAR; omega
  have hp := Nat.mul_le_mul_left P.cap0 (Nat.pow_le_pow_right (by decide : 2 > 0) hd)
  unfold capAt; exact Nat.min_eq_left (by omega)

/-- With a start of at least one, the cap reaches the ceiling within 256
doublings of deployment. -/
theorem capAt_saturates_by_256 (P : Params) (t : Nat) (h0 : 1 ≤ P.cap0)
    (hmax : P.capMax < 2 ^ 256) (ht : P.genesis + 256 * YEAR ≤ t) :
    capAt P t = P.capMax := by
  have hd : 256 ≤ (t - P.genesis) / YEAR := by unfold YEAR at *; omega
  have hp : 2 ^ 256 ≤ 2 ^ ((t - P.genesis) / YEAR) := Nat.pow_le_pow_right (by decide) hd
  have : 2 ^ ((t - P.genesis) / YEAR) ≤ P.cap0 * 2 ^ ((t - P.genesis) / YEAR) :=
    Nat.le_mul_of_pos_left _ h0
  unfold capAt; exact Nat.min_eq_left (by omega)

end Formal.Nox
