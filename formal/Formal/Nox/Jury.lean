/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The verdict of a jury. Five bonded machines each reveal a vote of eight bits
(one per claim or question). Bit `b` of the outcome is set exactly when at
least three revealed votes set it. With fewer than three revealed votes
there is no verdict. The theorems: three equal votes decide the outcome
whatever the other two say, and the jury fee is shared among the winners
with nothing lost to rounding.
-/

namespace Formal.Nox.Jury

/-- Seats on a panel, and the majority. -/
def SIZE : Nat := 5
def MAJORITY : Nat := 3
/-- Bits in a vote. -/
def BITS : Nat := 8

/-- How many of the revealed votes set bit `b`. -/
def cnt (b : Nat) (rs : List Nat) : Nat := (rs.filter (fun x => x.testBit b)).length

/-- How many revealed votes equal `v`. -/
def agree (v : Nat) (rs : List Nat) : Nat := (rs.filter (fun x => x == v)).length

/-- Bit `b` of the outcome. -/
def outBit (rs : List Nat) (b : Nat) : Bool := decide (MAJORITY ≤ cnt b rs)

/-- The outcome as the contract packs it: bit `b` for each `b < 8`. -/
def outcome (rs : List Nat) : Nat :=
  (List.range BITS).foldr (fun b acc => acc + if outBit rs b then 2 ^ b else 0) 0

/-- A verdict exists only with a majority of the panel revealed. -/
def verdict (rs : List Nat) : Option Nat :=
  if MAJORITY ≤ rs.length then some (outcome rs) else none

theorem cnt_ge_agree (b v : Nat) (hv : v.testBit b = true) :
    ∀ rs : List Nat, agree v rs ≤ cnt b rs
  | [] => Nat.le_refl _
  | x :: rs => by
    have ih := cnt_ge_agree b v hv rs
    unfold agree cnt at *
    by_cases hx : x = v
    · subst hx; simp [List.filter_cons, hv]; omega
    · have : (x == v) = false := by simp [hx]
      by_cases ht : x.testBit b = true <;> simp [List.filter_cons, this, ht] <;> omega

theorem cnt_add_agree (b v : Nat) (hv : v.testBit b = false) :
    ∀ rs : List Nat, cnt b rs + agree v rs ≤ rs.length
  | [] => Nat.le_refl _
  | x :: rs => by
    have ih := cnt_add_agree b v hv rs
    unfold agree cnt at *
    by_cases hx : x = v
    · subst hx; simp [List.filter_cons, hv]; omega
    · have : (x == v) = false := by simp [hx]
      by_cases ht : x.testBit b = true <;> simp [List.filter_cons, this, ht] <;> omega

/-- Three equal votes decide every bit of the outcome, whatever the other
two revealed votes are. -/
theorem majority_decides_bit (v b : Nat) (rs : List Nat) (hlen : rs.length ≤ SIZE)
    (hm : MAJORITY ≤ agree v rs) : outBit rs b = v.testBit b := by
  unfold outBit
  cases hv : v.testBit b
  · have := cnt_add_agree b v hv rs
    unfold SIZE MAJORITY at *; simp; omega
  · have := cnt_ge_agree b v hv rs
    unfold MAJORITY at *; simp; omega

set_option maxRecDepth 100000 in
/-- With eight bits, a word below 256 is the sum of its bits. -/
theorem bits_sum (v : Nat) (h : v < 256) :
    (List.range BITS).foldr (fun b acc => acc + if v.testBit b then 2 ^ b else 0) 0 = v := by
  revert v; decide

/-- Three equal votes are the verdict. -/
theorem majority_decides (v : Nat) (hv : v < 256) (rs : List Nat) (hlen : rs.length ≤ SIZE)
    (hm : MAJORITY ≤ agree v rs) : verdict rs = some v := by
  have hl : MAJORITY ≤ rs.length :=
    Nat.le_trans hm (List.length_filter_le _ _)
  unfold verdict; rw [if_pos hl]; congr 1
  unfold outcome
  rw [← bits_sum v hv]
  congr 1; funext b acc
  rw [majority_decides_bit v b rs hlen hm]

/-- Fewer than three revealed votes give no verdict. -/
theorem no_quorum_no_verdict (rs : List Nat) (h : rs.length < MAJORITY) : verdict rs = none := by
  unfold verdict; rw [if_neg (by omega)]

/-- The jury fee split among `n` winners: each gets `fee / n` and the
remainder, under one wei per winner, goes to the team (since review T1b,
the DEAD address in the settlement); nothing is lost. -/
theorem jury_fee_conserved (fee n : Nat) (hn : 0 < n) :
    n * (fee / n) + (fee - n * (fee / n)) = fee ∧ fee - n * (fee / n) < n := by
  have h1 := Nat.div_add_mod fee n
  have h2 := Nat.mod_lt fee hn
  constructor <;> omega

end Formal.Nox.Jury
