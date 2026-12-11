/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Theorem 1 of the shielded pool (docs/security/private-transfers/lean.md): the
transfer AIR checks its balance equations in the Goldilocks field, and with
every value, fee, tip and amount below 2^61 (the pool VALUE_LIMIT and the
The range check of AIR) they hold in the integers. An ETH transfer sums its two
equations into one of six terms a side; a token transfer keeps two, the token
one and the ETH one that pays the fee and the tip. Six terms below 2^61 sum
below 0.75 · 2^64, under the modulus.
-/

namespace Formal.Nox.Conserve

/-- The Goldilocks prime. -/
def P : Nat := 2 ^ 64 - 2 ^ 32 + 1

/-- Values the range check admits. -/
def V : Nat := 2 ^ 61

theorem eq_of_mod_eq {a b : Nat} (h : a % P = b % P) (ha : a < P) (hb : b < P) : a = b := by
  rwa [Nat.mod_eq_of_lt ha, Nat.mod_eq_of_lt hb] at h

theorem six_lt : 6 * V < P := by unfold V P; decide

/-- **An ETH transfer conserves value in the integers.** -/
theorem eth_conserves (vi0 vi1 ain vo0 vo1 vo2 aout fee tip : Nat)
    (b1 : vi0 < V) (b2 : vi1 < V) (b3 : ain < V) (b4 : vo0 < V) (b5 : vo1 < V)
    (b6 : vo2 < V) (b7 : aout < V) (b8 : fee < V) (b9 : tip < V)
    (h : (vi0 + vi1 + ain) % P = (vo0 + vo1 + vo2 + aout + fee + tip) % P) :
    vi0 + vi1 + ain = vo0 + vo1 + vo2 + aout + fee + tip := by
  have := six_lt
  exact eq_of_mod_eq h (by omega) (by omega)

/-- **A token transfer conserves both assets in the integers**: the token
    from its first input and the deposit to two outputs and the withdrawal,
    and ETH from its second input to the third output, the fee and the tip. -/
theorem token_conserves (vi0 vi1 ain vo0 vo1 vo2 aout fee tip : Nat)
    (b1 : vi0 < V) (b2 : vi1 < V) (b3 : ain < V) (b4 : vo0 < V) (b5 : vo1 < V)
    (b6 : vo2 < V) (b7 : aout < V) (b8 : fee < V) (b9 : tip < V)
    (ht : (vi0 + ain) % P = (vo0 + vo1 + aout) % P)
    (he : vi1 % P = (vo2 + fee + tip) % P) :
    vi0 + ain = vo0 + vo1 + aout ∧ vi1 = vo2 + fee + tip := by
  have := six_lt
  exact ⟨eq_of_mod_eq ht (by omega) (by omega), eq_of_mod_eq he (by omega) (by omega)⟩

/-- Without the range check the field equation proves nothing: a sum that
    wraps the modulus balances a side it does not equal. -/
theorem wrap_without_bound : (P + 1) % P = 1 % P ∧ P + 1 ≠ 1 := by
  unfold P; decide

end Formal.Nox.Conserve
