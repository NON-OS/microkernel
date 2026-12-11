/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The pairing of the machine bond with the settlement. The bond names its
settlement and its jury once, at construction (`settlement`, `jury`), and
only those two may lock or unlock stake (`onlyLocker` in the bond). The
the constructor of the settlement refuses a bond that does not name it
(nox/vyper/src/NoxWorkSettlement.vy, "not paired"). So exactly one
settlement can move the locked stake of a machine, and locked stake never
exceeds the bond.
-/

import Formal.Nox.Ledger

namespace Formal.Nox

/-- A machine id. -/
abbrev Mid := Nat

/-- The lock state of the bond, with the two lockers fixed at construction. -/
structure Bond where
  settlement : Addr
  jury : Addr
  bond : Mid → Nat
  locked : Mid → Nat

/-- The two calls that move locked stake. -/
inductive LockCall
  | lock (m : Mid) (amount : Nat)
  | unlock (m : Mid) (amount : Nat)

/-- The lockers. -/
def Bond.locker (b : Bond) (c : Addr) : Prop := c = b.settlement ∨ c = b.jury

instance (b : Bond) (c : Addr) : Decidable (b.locker c) := by
  unfold Bond.locker; exact inferInstance

/-- `f` with `v` at `m`. -/
def setAt (f : Mid → Nat) (m : Mid) (v : Nat) : Mid → Nat :=
  fun x => if x = m then v else f x

/-- One call by `c`; `none` is a revert. -/
def lockStep (b : Bond) (c : Addr) : LockCall → Option Bond
  | .lock m a =>
    if b.locker c ∧ b.locked m + a ≤ b.bond m then
      some { b with locked := setAt b.locked m (b.locked m + a) }
    else none
  | .unlock m a =>
    if b.locker c ∧ a ≤ b.locked m then
      some { b with locked := setAt b.locked m (b.locked m - a) }
    else none

/-- Only the settlement or the jury changes locked stake. -/
theorem lock_only_lockers (b b' : Bond) (c : Addr) (k : LockCall)
    (h : lockStep b c k = some b') : c = b.settlement ∨ c = b.jury := by
  cases k <;> simp only [lockStep] at h <;> split at h <;> simp at h <;> rename_i hc <;>
    exact hc.1

/-- A lock call leaves the lockers as they were. -/
theorem lockers_fixed (b b' : Bond) (c : Addr) (k : LockCall)
    (h : lockStep b c k = some b') : b'.settlement = b.settlement ∧ b'.jury = b.jury := by
  cases k <;> simp only [lockStep] at h <;> split at h <;> simp at h <;> subst h <;>
    exact ⟨rfl, rfl⟩

/-- Locked stake never exceeds the bond. -/
theorem locked_le_bond (b b' : Bond) (c : Addr) (k : LockCall)
    (hb : ∀ m, b.locked m ≤ b.bond m) (h : lockStep b c k = some b') :
    ∀ m, b'.locked m ≤ b'.bond m := by
  intro m
  cases k with
  | lock x a =>
    simp only [lockStep] at h; split at h <;> simp at h; rename_i hc; subst h
    simp only [setAt]; split
    · rename_i e; subst e; exact hc.2
    · exact hb m
  | unlock x a =>
    simp only [lockStep] at h; split at h <;> simp at h; subst h
    simp only [setAt]; split
    · rename_i e; subst e; have := hb m; omega
    · exact hb m

/-- The constructor check of the settlement: the bond names this settlement. -/
def Paired (b : Bond) (s : Addr) : Prop := b.settlement = s

/-- A bond pairs with one settlement only. -/
theorem paired_unique (b : Bond) (s₁ s₂ : Addr) (h₁ : Paired b s₁) (h₂ : Paired b s₂) :
    s₁ = s₂ := h₁.symm.trans h₂

/-- No settlement but the paired one can lock stake, unless it is the jury. -/
theorem unpaired_cannot_lock (b b' : Bond) (s : Addr) (k : LockCall)
    (hs : ¬ Paired b s) (hj : s ≠ b.jury) : lockStep b s k ≠ some b' := by
  intro h
  rcases lock_only_lockers b b' s k h with e | e
  · exact hs e.symm
  · exact hj e

end Formal.Nox
