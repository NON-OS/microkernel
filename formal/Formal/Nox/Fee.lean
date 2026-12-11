/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The NOX fee and its split, as the settlement contract computes them
(nox/vyper/src/fee_split.vy). The fee is 10% of each payment, rounded down.
Of the fee, 30% goes to the address of the team and 20% to the creators' pool,
both rounded down, and the work pool takes the rest, so the three parts sum
to the fee to the wei. Every quantity is a `Nat`; the contract `uint256`
arithmetic is shown not to overflow on any amount below 2^256.
-/

namespace Formal.Nox

/-- Basis points in one whole. -/
def BPS : Nat := 10000
/-- The fee in basis points: 10%. A constant, not a parameter. -/
def FEE_BPS : Nat := 1000

/-- The fee on a payment, as the contract computes it. -/
def feeOf (amount : Nat) : Nat := amount / 10

/-- The three parts of a fee. -/
structure Parts where
  fee : Nat
  work : Nat
  creators : Nat
  team : Nat
deriving Repr, DecidableEq

/-- The split of a fee, as the contract computes it. -/
def parts (fee : Nat) : Parts :=
  { fee := fee
    team := fee * 3 / 10
    creators := fee / 5
    work := fee - fee * 3 / 10 - fee / 5 }

/-- The split of the fee on a payment. -/
def split (amount : Nat) : Parts := parts (feeOf amount)

/-- `amount / 10` is the fee at `FEE_BPS` basis points. -/
theorem feeOf_bps (a : Nat) : feeOf a = a * FEE_BPS / BPS := by
  unfold feeOf FEE_BPS BPS; omega

/-- The fee is at most 10% of the payment, and less than one wei short of it. -/
theorem fee_bounds (a : Nat) : 10 * feeOf a ≤ a ∧ a < 10 * (feeOf a + 1) := by
  unfold feeOf; omega

/-- The payee part and the fee sum to the payment. -/
theorem payee_plus_fee (a : Nat) : (a - feeOf a) + feeOf a = a := by
  unfold feeOf; omega

/-- The three parts sum to the fee, to the wei. -/
theorem parts_sum (f : Nat) :
    (parts f).work + (parts f).creators + (parts f).team = f := by
  simp only [parts]; omega

/-- The parts of the fee on a payment sum to that fee. -/
theorem split_sum (a : Nat) :
    (split a).work + (split a).creators + (split a).team = feeOf a :=
  parts_sum (feeOf a)

/-- `fee / 5` is 20% of the fee, rounded down. -/
theorem creators_eq (f : Nat) : (parts f).creators = f * 2 / 10 := by
  simp only [parts]; omega

/-- The team receives 30% of the fee, less than one wei short of it. -/
theorem team_bounds (f : Nat) :
    10 * (parts f).team ≤ 3 * f ∧ 3 * f < 10 * (parts f).team + 10 := by
  simp only [parts]; omega

/-- The creators' pool receives 20% of the fee, less than one wei short. -/
theorem creators_bounds (f : Nat) :
    10 * (parts f).creators ≤ 2 * f ∧ 2 * f < 10 * (parts f).creators + 10 := by
  simp only [parts]; omega

/-- The work pool receives 50% of the fee and at most 1.8 wei over it: the
rounding of the other two parts, never more. -/
theorem work_bounds (f : Nat) :
    5 * f ≤ 10 * (parts f).work ∧ 10 * (parts f).work ≤ 5 * f + 18 := by
  simp only [parts]; omega

/-- When the fee is a multiple of ten wei the split is exact: 50/20/30. -/
theorem split_exact (f : Nat) (h : f % 10 = 0) :
    10 * (parts f).work = 5 * f ∧ 10 * (parts f).creators = 2 * f ∧
      10 * (parts f).team = 3 * f := by
  simp only [parts]; omega

/-- No part ever exceeds the fee, and the fee never exceeds the payment. -/
theorem parts_le_fee (f : Nat) :
    (parts f).work ≤ f ∧ (parts f).creators ≤ f ∧ (parts f).team ≤ f := by
  simp only [parts]
  exact ⟨Nat.le_trans (Nat.sub_le _ _) (Nat.sub_le _ _), by omega, by omega⟩

/-- The contract `uint256` arithmetic does not overflow: for every amount
below 2^256, `fee * 3` is below 2^256. -/
theorem no_overflow (a : Nat) (h : a < 2 ^ 256) : feeOf a * 3 < 2 ^ 256 := by
  unfold feeOf; omega

/-- The subtractions of the contract do not underflow. -/
theorem no_underflow (f : Nat) : f * 3 / 10 + f / 5 ≤ f := by omega

end Formal.Nox
