/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The machine bond token ledger, nox/vyper/src/NoxMachineBond.vy and its
bond_*.vy modules. Every call that moves NOX keeps

  balance = Σ bonds + Σ credits + reserved + undistributed

with `totalBonded` the sum of the bond of every machine, `totalActiveBond` the sum
of the active machines' bonds and `totalCredit` the sum of the credits: the
bond `_owed()` is exactly its balance, never just below it. `nox_flow.vy`
refuses a transfer that moves other than the amount asked, so `pull` and
`send` move the balance by exactly that.

Machines are a list indexed by registration order. Checked arithmetic that
would underflow reverts (`none`): a harvest above `reserved` and a
distribution setting aside more than its pot. `Reward.lean` proves neither
happens. Locks, the draw and attestations move no NOX and are not modelled;
a forfeit takes any amount up to the bond of a machine, which covers every lock.
-/

import Formal.Nox.Reward

namespace Formal.Nox.Bond

open Formal.Nox.Reward (ceilDiv)

abbrev Addr := Nat

inductive Status where | active | exiting | closed | slashed
  deriving DecidableEq

structure Mach where
  owner : Addr
  bond : Nat
  status : Status
  debt : Nat

structure St where
  ms : List Mach
  credits : List (Addr × Nat)
  totalBonded : Nat
  totalActive : Nat
  acc : Nat
  undist : Nat
  reserved : Nat
  totalCredit : Nat
  bal : Nat

/-- `bond_reward.vy` `ACC`. -/
def A : Nat := 10 ^ 18

/-- `_pending`: an active machine accrual rounded down, less its debt. -/
def pending (acc : Nat) (m : Mach) : Nat :=
  if m.status = .active then m.bond * acc / A - m.debt else 0

/-- `_debt`: an active machine accrual rounded up. -/
def debtOf (acc : Nat) (m : Mach) : Nat :=
  if m.status = .active then ceilDiv (m.bond * acc) A else 0

def actOf (m : Mach) : Nat := if m.status = .active then m.bond else 0

def sumF (f : Mach → Nat) : List Mach → Nat
  | [] => 0
  | m :: ms => f m + sumF f ms

def sumC : List (Addr × Nat) → Nat
  | [] => 0
  | (_, v) :: cs => v + sumC cs

/-- `who` credit. -/
def creditOf (who : Addr) : List (Addr × Nat) → Nat
  | [] => 0
  | (a, v) :: cs => (if a = who then v else 0) + creditOf who cs

/-- `_credit`. -/
def credit (s : St) (a : Addr) (v : Nat) : St :=
  { s with credits := (a, v) :: s.credits, totalCredit := s.totalCredit + v }

/-- `_harvest` of machine `m`: its pending share moves from `reserved` to the credit of its owner. -/
def harvest (s : St) (m : Mach) : Option St :=
  if pending s.acc m ≤ s.reserved then
    some (credit { s with reserved := s.reserved - pending s.acc m } m.owner (pending s.acc m))
  else none

/-- `_distribute`: the pot is `amt` plus what was carried; with no active
    bond it goes to the treasury, else its share rounded up is set aside. -/
def distribute (s : St) (amt : Nat) (treasury : Addr) : Option St :=
  if s.totalActive = 0 then some (credit { s with undist := 0 } treasury (amt + s.undist))
  else
    let per := (amt + s.undist) * A / s.totalActive
    let aside := ceilDiv (per * s.totalActive) A
    if aside ≤ amt + s.undist then
      some { s with acc := s.acc + per, reserved := s.reserved + aside, undist := amt + s.undist - aside }
    else none

/-- Machine `i` becomes `m`, its debt rebased (`_rebase`). -/
def put (s : St) (i : Nat) (m : Mach) : St :=
  { s with ms := s.ms.set i { m with debt := debtOf s.acc m } }

def tot (s : St) (tb ta : Nat) : St := { s with totalBonded := tb, totalActive := ta }

/-- `_take`: up to `want` of machine `i` bond, and the amount taken. -/
def take (s : St) (i want : Nat) : Option (St × Nat) :=
  match s.ms[i]? with
  | none => some (s, 0)
  | some m =>
    if (m.status = .active ∨ m.status = .exiting) ∧ min want m.bond ≠ 0 then
      let a := min want m.bond
      let m' : Mach := { m with bond := m.bond - a }
      (harvest s m).map fun s1 =>
        (tot (put s1 i m') (s1.totalBonded - a) (s1.totalActive - actOf m + actOf m'), a)
    else some (s, 0)

def takeAll (s : St) : List (Nat × Nat) → Option (St × Nat)
  | [] => some (s, 0)
  | (i, w) :: ts => (take s i w).bind fun (s1, a) => (takeAll s1 ts).map fun (s2, b) => (s2, a + b)

def creditAll (s : St) (v : Nat) : List Addr → St
  | [] => s
  | w :: ws => creditAll (credit s w v) v ws

/-- The calls that move NOX. -/
inductive Op where
  | register (owner amt : Nat)
  | topUp (i amt : Nat)
  | requestExit (i : Nat)
  | withdrawBond (i : Nat)
  | claimRewards (i : Nat)
  | withdrawCredit (who : Addr)
  | slash (i : Nat) (prover treasury : Addr)
  | forfeit (losers : List (Nat × Nat)) (winners : List Addr) (treasury : Addr)

def step (s : St) : Op → Option St
  | .register owner amt =>
    let m : Mach := ⟨owner, amt, .active, 0⟩
    let m' : Mach := { m with debt := debtOf s.acc m }
    some { s with ms := s.ms ++ [m'], totalBonded := s.totalBonded + amt,
                  totalActive := s.totalActive + amt, bal := s.bal + amt }
  | .topUp i amt =>
    match s.ms[i]? with
    | some m =>
      let m' : Mach := { m with bond := m.bond + amt }
      if m.status = .active then (harvest s m).map fun s1 =>
        { tot (put s1 i m') (s1.totalBonded + amt) (s1.totalActive + amt) with bal := s1.bal + amt }
      else none
    | none => none
  | .requestExit i =>
    match s.ms[i]? with
    | some m =>
      let m' : Mach := { m with status := .exiting }
      if m.status = .active then (harvest s m).map fun s1 =>
        { (put s1 i m') with totalActive := s1.totalActive - m.bond }
      else none
    | none => none
  | .withdrawBond i =>
    match s.ms[i]? with
    | some m =>
      if m.status = .exiting then
        let m' : Mach := { m with bond := 0, status := .closed }
        some (credit { s with ms := s.ms.set i m', totalBonded := s.totalBonded - m.bond }
          m.owner m.bond)
      else none
    | none => none
  | .claimRewards i =>
    match s.ms[i]? with
    | some m => (harvest s m).map fun s1 => put s1 i m
    | none => none
  | .withdrawCredit who =>
    let v := creditOf who s.credits
    some { s with credits := s.credits.filter (fun e => e.1 ≠ who),
                  totalCredit := s.totalCredit - v, bal := s.bal - v }
  | .slash i prover treasury =>
    match s.ms[i]? with
    | some m =>
      if m.status = .active ∨ m.status = .exiting then (harvest s m).bind fun s1 =>
        let m' : Mach := { m with bond := 0, status := .slashed, debt := 0 }
        let s2 := tot { s1 with ms := s1.ms.set i m' } (s1.totalBonded - m.bond) (s1.totalActive - actOf m)
        distribute (credit s2 prover (m.bond / 2)) (m.bond - m.bond / 2) treasury
      else none
    | none => none
  | .forfeit losers winners treasury =>
    (takeAll s losers).bind fun (s1, t) =>
      if t = 0 then some s1
      else
        let share := if winners = [] then 0 else t / winners.length
        distribute (creditAll s1 share winners) (t - share * winners.length) treasury

def run (s : St) : List Op → Option St
  | [] => some s
  | op :: ops => (step s op).bind fun s' => run s' ops

/-- The bond at deployment. -/
def init : St := ⟨[], [], 0, 0, 0, 0, 0, 0, 0⟩

/-- The ledger with `c` tokens in flight inside a call: taken from bonds
    and not yet credited or set aside. -/
structure Inv (s : St) (c : Nat) : Prop where
  bal : s.bal = s.totalBonded + s.totalCredit + s.reserved + s.undist + c
  bonded : s.totalBonded = sumF (·.bond) s.ms
  active : s.totalActive = sumF actOf s.ms
  credit : s.totalCredit = sumC s.credits

/-- Everything the ledger keeps between calls. -/
def Good (s : St) : Prop := Inv s 0

end Formal.Nox.Bond
