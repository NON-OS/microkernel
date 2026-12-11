/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The token interface the NOX set relies on. The set holds $NOX
(0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA, after its final upgrade) and
calls only its ERC-20 transfer, transferFrom and approve. A transfer takes
`a` from the sender and gives `a` to the receiver (`move`). Over any list
of holders that counts sender and receiver equally often, the sum of
balances is the same after as before (`transfer_keeps_sum`).

What the set assumes of the token is stated as a hypothesis, `Assumed`,
never as an axiom: 18 decimals and a supply below 2^61 · 10^9 base units.
nox/vyper/tools/deploy_plan.py checks both on the chain before deployment
and again after it. From the bound, one shielded note, counted in units of
10^9 base units below 2^61, holds the whole supply (`note_holds_supply`).
Exact transfers between an account and the set are the third assumption;
nox_flow.vy refuses any transfer that does not move the amount asked.
-/

namespace Formal.Nox.Token

abbrev Addr := Nat

def sumOver (bal : Addr → Nat) : List Addr → Nat
  | [] => 0
  | x :: xs => bal x + sumOver bal xs

def cnt (a : Addr) : List Addr → Nat
  | [] => 0
  | x :: xs => (if x = a then 1 else 0) + cnt a xs

/-- An ERC-20 transfer as the set relies on it: `a` from `s` to `d`. -/
def move (bal : Addr → Nat) (s d : Addr) (a : Nat) : Addr → Nat :=
  fun x => if x = s then bal s - a else if x = d then bal d + a else bal x

theorem move_sum (bal : Addr → Nat) (s d : Addr) (a : Nat) (hsd : s ≠ d) (ha : a ≤ bal s) :
    ∀ L : List Addr, sumOver (move bal s d a) L + a * cnt s L = sumOver bal L + a * cnt d L := by
  intro L
  induction L with
  | nil => simp [sumOver, cnt]
  | cons x xs ih =>
    by_cases h1 : x = s
    · subst h1
      have hd : ¬ x = d := hsd
      have hm : move bal x d a x = bal x - a := by simp [move]
      have hi := ih
      simp only [sumOver, cnt, hm, if_neg hd, ite_true, eq_self_iff_true, Nat.mul_add, Nat.mul_one,
        Nat.mul_zero, Nat.add_zero, Nat.zero_add]
      omega
    · by_cases h2 : x = d
      · subst h2
        have hm : move bal s x a x = bal x + a := by simp [move, Ne.symm hsd]
        have hi := ih
        simp only [sumOver, cnt, hm, if_neg h1, ite_true, eq_self_iff_true, Nat.mul_add,
          Nat.mul_one, Nat.mul_zero, Nat.add_zero, Nat.zero_add]
        omega
      · have hm : move bal s d a x = bal x := by simp [move, h1, h2]
        have hi := ih
        simp only [sumOver, cnt, hm, if_neg h1, if_neg h2, Nat.mul_add, Nat.mul_zero,
          Nat.add_zero, Nat.zero_add]
        omega

/-- A transfer keeps the sum of balances over any
list of holders that counts sender and receiver equally often. A transfer
to oneself changes no balance. -/
theorem transfer_keeps_sum (bal : Addr → Nat) (s d : Addr) (a : Nat) (L : List Addr)
    (hsd : s ≠ d) (ha : a ≤ bal s) (hc : cnt s L = cnt d L) :
    sumOver (move bal s d a) L = sumOver bal L := by
  have := move_sum bal s d a hsd ha L
  rw [hc] at this
  omega

/-- What the set assumes of the token, as a hypothesis: 18 decimals and a
supply below 2^61 · 10^9 base units. -/
structure Assumed (decimals supply : Nat) : Prop where
  decimals_18 : decimals = 18
  supply_bound : supply < 2 ^ 61 * 10 ^ 9

/-- Under the assumption, the whole supply, in units of 10^9 base units, is
below 2^61: one shielded note can hold all of it. -/
theorem note_holds_supply (decimals supply : Nat) (h : Assumed decimals supply) :
    supply / 10 ^ 9 < 2 ^ 61 :=
  Nat.div_lt_of_lt_mul (by rw [Nat.mul_comm]; exact h.supply_bound)

end Formal.Nox.Token
