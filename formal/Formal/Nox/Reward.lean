/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The machine bond slash-share accounting, which must never owe more than it
set aside. The share of a slashed bond is spread over the active bonds by an
accumulator `acc` (scaled by `A`): a machine with bond `b` and debt `d` may
harvest `b * acc / A - d`, rounded down. The reference rounds the debt down
and the amount set aside down too, so a harvest can exceed what was set
aside by up to a unit per machine per distribution. Here the rule is:

- the amount set aside for a distribution of `p` per scaled bond is
  `ceil(p * T / A)`, `T` the total active bond, and is never above the pot;
- the debt of a machine after a harvest is `ceil(b * acc / A)`.

Under it, `Covered`: the amount set aside and not yet harvested, scaled,
covers the scaled claim of every active machine. It holds after a
distribution, a harvest, a machine joining and a machine leaving, so every
harvest is paid in full from what was set aside.
-/

namespace Formal.Nox.Reward

/-- An active machine: its bond and its reward debt. -/
structure M where
  b : Nat
  d : Nat

/-- `x / A` rounded up. -/
def ceilDiv (x A : Nat) : Nat := (x + A - 1) / A

/-- The claim of a machine, scaled by `A`: what it accrued since its debt was set. -/
def owed (A acc : Nat) (m : M) : Nat := m.b * acc - m.d * A

/-- What a machine may harvest: its accrual rounded down, less its debt. -/
def pending (A acc : Nat) (m : M) : Nat := m.b * acc / A - m.d

/-- The machine after a harvest: its debt is its accrual, rounded up. -/
def rebased (A acc : Nat) (m : M) : M := ⟨m.b, ceilDiv (m.b * acc) A⟩

def total : List M → Nat
  | [] => 0
  | m :: ms => m.b + total ms

def owedSum (A acc : Nat) : List M → Nat
  | [] => 0
  | m :: ms => owed A acc m + owedSum A acc ms

/-- The invariant: what is set aside covers the claim of every active machine. -/
def Covered (A acc R : Nat) (ms : List M) : Prop := owedSum A acc ms ≤ R * A

theorem ceilDiv_mul_ge (x A : Nat) (hA : 0 < A) : x ≤ ceilDiv x A * A := by
  unfold ceilDiv
  have h1 := Nat.div_add_mod (x + A - 1) A
  have h2 := Nat.mod_lt (x + A - 1) hA
  rw [Nat.mul_comm]
  generalize A * ((x + A - 1) / A) = q at *
  omega

/-- What is set aside is never above the pot it comes from. -/
theorem ceilDiv_le (x y A : Nat) (hA : 0 < A) (h : x ≤ y * A) : ceilDiv x A ≤ y := by
  unfold ceilDiv
  have : (x + A - 1) / A < y + 1 := by
    rw [Nat.div_lt_iff_lt_mul hA, Nat.add_mul, Nat.one_mul]
    omega
  omega

theorem owed_step (A acc p : Nat) (m : M) : owed A (acc + p) m ≤ owed A acc m + m.b * p := by
  unfold owed
  rw [Nat.mul_add]
  generalize m.b * acc = x
  generalize m.b * p = y
  omega

theorem owedSum_step (A acc p : Nat) (ms : List M) :
    owedSum A (acc + p) ms ≤ owedSum A acc ms + total ms * p := by
  induction ms with
  | nil => simp [owedSum, total]
  | cons m ms ih =>
    simp only [owedSum, total]
    have := owed_step A acc p m
    rw [Nat.add_mul]
    omega

/-- A distribution of `p` per scaled bond, with `ceil(p T / A)` set aside,
keeps every claim covered. -/
theorem distribute (A acc R p : Nat) (ms : List M) (hA : 0 < A) (h : Covered A acc R ms) :
    Covered A (acc + p) (R + ceilDiv (p * total ms) A) ms := by
  unfold Covered at *
  have h1 := owedSum_step A acc p ms
  have h2 := ceilDiv_mul_ge (p * total ms) A hA
  rw [Nat.add_mul, Nat.mul_comm (total ms) p] at *
  omega

theorem pending_le_owed (A acc : Nat) (m : M) : pending A acc m * A ≤ owed A acc m := by
  unfold pending owed
  have h := Nat.div_mul_le_self (m.b * acc) A
  rw [Nat.mul_sub_right_distrib]
  generalize m.b * acc / A * A = q at *
  generalize m.b * acc = x at *
  omega

theorem rebased_owes_nothing (A acc : Nat) (m : M) (hA : 0 < A) :
    owed A acc (rebased A acc m) = 0 := by
  unfold owed rebased
  have := ceilDiv_mul_ge (m.b * acc) A hA
  simp only
  omega

theorem owedSum_append (A acc : Nat) (xs ys : List M) :
    owedSum A acc (xs ++ ys) = owedSum A acc xs + owedSum A acc ys := by
  induction xs with
  | nil => simp [owedSum]
  | cons m ms ih =>
    rw [List.cons_append]
    simp only [owedSum]
    rw [ih]
    omega

/-- A harvest is paid in full from what was set aside, and after it, with
the debt reset of the machine, every claim is still covered. -/
theorem harvest (A acc R : Nat) (pre post : List M) (m : M) (hA : 0 < A)
    (h : Covered A acc R (pre ++ m :: post)) :
    pending A acc m ≤ R ∧
      Covered A acc (R - pending A acc m) (pre ++ rebased A acc m :: post) := by
  unfold Covered at *
  rw [owedSum_append] at *
  simp only [owedSum] at *
  have h1 := pending_le_owed A acc m
  have h2 := rebased_owes_nothing A acc m hA
  have hp : pending A acc m ≤ R := by
    apply Nat.le_of_mul_le_mul_left (c := A) _ hA
    rw [Nat.mul_comm A, Nat.mul_comm A]
    omega
  refine ⟨hp, ?_⟩
  rw [Nat.mul_sub_right_distrib]
  omega

/-- A machine joins with its debt at its accrual, rounded up: it owes
nothing yet, and every claim stays covered. -/
theorem join (A acc R b : Nat) (ms : List M) (hA : 0 < A) (h : Covered A acc R ms) :
    Covered A acc R (⟨b, ceilDiv (b * acc) A⟩ :: ms) := by
  unfold Covered at *
  simp only [owedSum]
  have := rebased_owes_nothing A acc ⟨b, 0⟩ hA
  simp only [rebased] at this
  omega

/-- A machine leaving, after its harvest, only removes a claim. -/
theorem leave (A acc R : Nat) (pre post : List M) (m : M)
    (h : Covered A acc R (pre ++ m :: post)) : Covered A acc R (pre ++ post) := by
  unfold Covered at *
  rw [owedSum_append] at *
  simp only [owedSum] at h
  omega

end Formal.Nox.Reward
