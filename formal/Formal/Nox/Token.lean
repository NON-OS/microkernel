/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

NOX v2 and its snapshot claim (nox/vyper/src/NoxToken.vy,
NoxClaim.vy). the balances of v2 change only by transfers, and a transfer
takes `a` from the sender and gives `a` to the receiver
(`NoxToken._move`). Over any list of holders that counts sender and
receiver equally often (each listed once, say), the sum of balances is the
same after as before: the supply of v2 never changes (`transfer_keeps_sum`).

The claim contract holds the whole supply from deployment: the old
the total supply of token at a snapshot block. Each address in the snapshot is
paid its old balance once. So paid plus held is always the supply, what is
paid is exactly the snapshot balances of those who claimed, and no address
is paid twice (`reachable_backed`, `claimed_once`). Nothing done to the old
token after the snapshot enters this model, because nothing in the
contract reads the old token.
-/

namespace Formal.Nox.Token

abbrev Addr := Nat

def sumOver (bal : Addr → Nat) : List Addr → Nat
  | [] => 0
  | x :: xs => bal x + sumOver bal xs

def cnt (a : Addr) : List Addr → Nat
  | [] => 0
  | x :: xs => (if x = a then 1 else 0) + cnt a xs

/-- `NoxToken._move`: `a` from `s` to `d`. -/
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

/-the supply of - v2 never changes: a transfer keeps the sum of balances over any
list of holders that counts sender and receiver equally often. A transfer
to oneself changes no balance. -/
theorem transfer_keeps_sum (bal : Addr → Nat) (s d : Addr) (a : Nat) (L : List Addr)
    (hsd : s ≠ d) (ha : a ≤ bal s) (hc : cnt s L = cnt d L) :
    sumOver (move bal s d a) L = sumOver bal L := by
  have := move_sum bal s d a hsd ha L
  rw [hc] at this
  omega

/-- The books of the claim contract: the v2 it still holds, what it has paid, and
the addresses that have claimed. `snap` is the snapshot: each address old
balance at the snapshot block, zero for an address outside it. -/
structure Claims where
  held : Nat
  paid : Nat
  claimed : List Addr

/-- `NoxClaim.claim`: an address in the snapshot that has not claimed is paid
its snapshot balance; anything else is refused. -/
def claim (snap : Addr → Nat) (c : Claims) (a : Addr) : Option Claims :=
  if a ∈ c.claimed ∨ snap a = 0 ∨ c.held < snap a then none
  else some ⟨c.held - snap a, c.paid + snap a, a :: c.claimed⟩

inductive Reachable (snap : Addr → Nat) (supply : Nat) : Claims → Prop
  | deploy : Reachable snap supply ⟨supply, 0, []⟩
  | step {c c' : Claims} (a : Addr) : Reachable snap supply c → claim snap c a = some c' →
      Reachable snap supply c'

/-- From deployment on: paid plus held is the supply; what was paid is
exactly the snapshot balances of the addresses that claimed; and no address
has claimed twice. -/
theorem reachable_backed (snap : Addr → Nat) (supply : Nat) (c : Claims)
    (h : Reachable snap supply c) :
    c.paid + c.held = supply ∧ c.paid = sumOver snap c.claimed ∧ c.claimed.Nodup := by
  induction h with
  | deploy => simp [sumOver]
  | step a _ hs ih =>
    simp only [claim] at hs
    split at hs
    · simp at hs
    · rename_i hc
      simp only [Option.some.injEq] at hs
      subst hs
      have hn : a ∉ _ := fun hm => hc (Or.inl hm)
      refine ⟨?_, ?_, List.nodup_cons.mpr ⟨hn, ih.2.2⟩⟩
      · simp only; omega
      · simp only [sumOver]; omega

/-- An address is paid at most once: a second claim is refused. -/
theorem claimed_once (snap : Addr → Nat) (c c' : Claims) (a : Addr)
    (h : claim snap c a = some c') : claim snap c' a = none := by
  simp only [claim] at h
  split at h
  · simp at h
  · simp only [Option.some.injEq] at h; subst h; simp [claim]

end Formal.Nox.Token
