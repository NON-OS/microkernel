/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

NOX v2 and its one-way migrator (nox/vyper/src/NoxToken.vy,
NoxMigrator.vy). the balances of v2 change only by transfers, and a transfer
takes `a` from the sender and gives `a` to the receiver
(`NoxToken._move`). Over any list of holders that counts sender and
receiver equally often (each listed once, say), the sum of balances is the
same after as before: the supply of v2 never changes (`transfer_keeps_sum`).

The migrator holds the whole supply from deployment. An exchange takes old
NOX, measures what arrived, and releases exactly that much v2; nothing
sends old NOX out. So the v2 released plus the v2 still held is always the
supply, and the v2 released never exceeds the old NOX locked
(`reachable_backed`).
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

/-- The books of the migrator: the v2 it still holds, the v2 released, and the
old NOX locked. -/
structure Mig where
  held : Nat
  released : Nat
  locked : Nat

/-- An exchange in which `arrived` old NOX arrived (at most what was asked;
less if the old token charged a fee) releases exactly `arrived` v2, and
refuses when the migrator holds less. -/
def exchange (m : Mig) (arrived : Nat) : Option Mig :=
  if arrived = 0 ∨ m.held < arrived then none
  else some ⟨m.held - arrived, m.released + arrived, m.locked + arrived⟩

inductive Reachable (supply : Nat) : Mig → Prop
  | deploy : Reachable supply ⟨supply, 0, 0⟩
  | step {m m' : Mig} (a : Nat) : Reachable supply m → exchange m a = some m' →
      Reachable supply m'

/-- From deployment on: released plus held is the supply, and the v2
released never exceeds the old NOX locked. -/
theorem reachable_backed (supply : Nat) (m : Mig) (h : Reachable supply m) :
    m.released + m.held = supply ∧ m.released ≤ m.locked := by
  induction h with
  | deploy => simp
  | step a _ hs ih =>
    simp only [exchange] at hs
    split at hs
    · simp at hs
    · rename_i hc
      simp only [Option.some.injEq] at hs
      subst hs
      simp only
      omega

/-- Old NOX never leaves: no exchange lowers what is locked. -/
theorem locked_never_falls (m m' : Mig) (a : Nat) (h : exchange m a = some m') :
    m.locked ≤ m'.locked := by
  simp only [exchange] at h
  split at h
  · simp at h
  · simp only [Option.some.injEq] at h; subst h; simp

end Formal.Nox.Token
