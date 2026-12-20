/-
Copyright (C) 2026 NONOS Contributors
SPDX-License-Identifier: AGPL-3.0-or-later
-/
import Mathlib.NumberTheory.LucasPrimality
import Mathlib.Tactic.NormNum.Prime

/-!
The Ed25519 field modulus 2^255 - 19 is prime, checked by a Pratt
certificate: each number `n` comes with a witness `a` and the primes of
`n - 1`, and `a` has order exactly `n - 1` mod `n`. Factors small enough
for trial division are left to `norm_num`. `q` is the largest prime
factor of p - 1 and `r` the largest of q - 1.
-/

namespace NonosExtraction.FieldPrime

/-- `b ^ e % m` by square and multiply over the low `k` bits of `e`. -/
def powMod (m : ℕ) : ℕ → ℕ → ℕ → ℕ
  | 0, _, _ => 1 % m
  | k + 1, b, e => (if e % 2 = 1 then b % m else 1 % m) * powMod m k (b * b % m) (e / 2) % m

theorem powMod_eq (m k b e : ℕ) (he : e < 2 ^ k) : powMod m k b e = b ^ e % m := by
  induction k generalizing b e with
  | zero =>
    obtain rfl : e = 0 := by omega
    simp [powMod]
  | succ k ih =>
    rw [powMod, ih _ _ (by rw [pow_succ] at he; omega), ← Nat.pow_mod, ← pow_two, ← pow_mul]
    conv_rhs => rw [← Nat.div_add_mod e 2]
    rcases Nat.mod_two_eq_zero_or_one e with h | h
    · rw [if_neg (by omega), h, add_zero, ← Nat.mul_mod, one_mul]
    · rw [if_pos h, h, pow_add, pow_one, ← Nat.mul_mod, mul_comm]

theorem pratt {n : ℕ} (a : ℕ) (fs : List ℕ) (hn : 1 < n ∧ n < 2 ^ 256)
    (hprod : fs.prod = n - 1) (hprimes : ∀ q ∈ fs, q.Prime) (hpow : powMod n 256 a (n - 1) = 1)
    (hq : ∀ q ∈ fs, powMod n 256 a ((n - 1) / q) ≠ 1) : n.Prime := by
  rw [powMod_eq _ _ _ _ (by omega)] at hpow
  apply lucas_primality n (a : ZMod n)
  · have := (ZMod.natCast_eq_natCast_iff' (a ^ (n - 1)) 1 n).mpr
      (by rw [hpow, Nat.mod_eq_of_lt hn.1])
    simpa using this
  · intro q hqp hqd h
    rw [← hprod] at hqd
    obtain ⟨r, hr, hqr⟩ := hqp.prime.dvd_prod_iff.mp hqd
    obtain rfl := (Nat.prime_dvd_prime_iff_eq hqp (hprimes r hr)).mp hqr
    apply hq q hr
    rw [powMod_eq _ _ _ _ (lt_of_le_of_lt (Nat.div_le_self _ _) (by omega))]
    have := (ZMod.natCast_eq_natCast_iff' (a ^ ((n - 1) / q)) 1 n).mp (by simpa using h)
    rwa [Nat.mod_eq_of_lt hn.1] at this

theorem prime_31757755568855353 : Nat.Prime 31757755568855353 :=
  pratt 10
    [2, 2, 2, 3, 31, 107, 223, 4153, 430751]
    (by decide +kernel) (by decide +kernel)
    (by simp only [List.forall_mem_cons]; exact ⟨by norm_num,
      by norm_num, by norm_num, by norm_num, by norm_num, by norm_num, by norm_num,
      by norm_num, by norm_num, nofun⟩)
    (by decide +kernel) (by decide +kernel)

theorem prime_2773320623 : Nat.Prime 2773320623 :=
  pratt 5
    [2, 2437, 569003]
    (by decide +kernel) (by decide +kernel)
    (by simp only [List.forall_mem_cons]; exact ⟨by norm_num,
      by norm_num, by norm_num, nofun⟩)
    (by decide +kernel) (by decide +kernel)

theorem prime_72106336199 : Nat.Prime 72106336199 :=
  pratt 7
    [2, 13, 2773320623]
    (by decide +kernel) (by decide +kernel)
    (by simp only [List.forall_mem_cons]; exact ⟨by norm_num,
      by norm_num, prime_2773320623, nofun⟩)
    (by decide +kernel) (by decide +kernel)

theorem prime_1919519569386763 : Nat.Prime 1919519569386763 :=
  pratt 2
    [2, 3, 7, 19, 47, 47, 127, 8574133]
    (by decide +kernel) (by decide +kernel)
    (by simp only [List.forall_mem_cons]; exact ⟨by norm_num,
      by norm_num, by norm_num, by norm_num, by norm_num, by norm_num, by norm_num,
      by norm_num, nofun⟩)
    (by decide +kernel) (by decide +kernel)

theorem prime_r : Nat.Prime 75445702479781427272750846543864801 :=
  pratt 7
    [2, 2, 2, 2, 2, 3, 3, 5, 5, 75707, 72106336199, 1919519569386763]
    (by decide +kernel) (by decide +kernel)
    (by simp only [List.forall_mem_cons]; exact ⟨by norm_num,
      by norm_num, by norm_num, by norm_num, by norm_num, by norm_num, by norm_num,
      by norm_num, by norm_num, by norm_num, prime_72106336199, prime_1919519569386763,
      nofun⟩)
    (by decide +kernel) (by decide +kernel)

theorem prime_q :
    Nat.Prime 74058212732561358302231226437062788676166966415465897661863160754340907 :=
  pratt 2
    [2, 3, 353, 57467, 132049, 1923133, 31757755568855353,
      75445702479781427272750846543864801]
    (by decide +kernel) (by decide +kernel)
    (by simp only [List.forall_mem_cons]; exact ⟨by norm_num,
      by norm_num, by norm_num, by norm_num, by norm_num, by norm_num,
      prime_31757755568855353, prime_r, nofun⟩)
    (by decide +kernel) (by decide +kernel)

theorem prime_p : Nat.Prime (2 ^ 255 - 19) :=
  pratt 2
    [2, 2, 3, 65147,
      74058212732561358302231226437062788676166966415465897661863160754340907]
    (by decide +kernel) (by decide +kernel)
    (by simp only [List.forall_mem_cons]; exact ⟨by norm_num,
      by norm_num, by norm_num, by norm_num,
      prime_q,
      nofun⟩)
    (by decide +kernel) (by decide +kernel)

#print axioms powMod_eq
#print axioms pratt
#print axioms prime_p

end NonosExtraction.FieldPrime
