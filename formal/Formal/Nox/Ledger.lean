/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The money of the settlement contract, as one state machine
(nox/vyper/src/settle_ledger.vy). Every NOX the contract holds is credit
(owed to an address and pulled by it), held (escrowed until a payment
settles or is refunded) or pooled (the work and creator pools). `Params`
is fixed at deployment: `step` reads it and no call returns a new one, so
no caller, the address of the team included, changes a parameter. The cap on
held funds doubles every year from deployment up to a ceiling, by time
alone.
-/

import Formal.Nox.Fee

namespace Formal.Nox

/-- An account address. -/
abbrev Addr := Nat

/-- One year in seconds: 365 days. -/
def YEAR : Nat := 31536000

/-- Everything fixed at deployment. -/
structure Params where
  team : Addr
  cap0 : Nat
  capMax : Nat
  genesis : Nat

/-- The cap on held funds at time `t`: the starting cap doubled once per
whole year since deployment, never above the ceiling. -/
def capAt (P : Params) (t : Nat) : Nat :=
  min P.capMax (P.cap0 * 2 ^ ((t - P.genesis) / YEAR))

/-- The money of the contract. -/
structure Ledger where
  credit : Addr → Nat
  held : Nat
  workPot : Nat
  creatorPot : Nat
  balance : Nat

/-- `f` with `v` added at `a`. -/
def bump (f : Addr → Nat) (a : Addr) (v : Nat) : Addr → Nat :=
  fun x => if x = a then f x + v else f x

/-- `f` with `a` cleared. -/
def clear (f : Addr → Nat) (a : Addr) : Addr → Nat :=
  fun x => if x = a then 0 else f x

/-- The money moves of the settlement. Which object authorises a move (an
order its buyer confirms, a window that has passed, a jury verdict) is the
business of the contracts above the ledger; the ledger checks the amounts. -/
inductive Call
  /-- A payment enters escrow: a purchase, a channel deposit, a bounty. -/
  | hold (amount : Nat)
  /-- An escrowed payment settles to its payee, the fee taken and split. -/
  | settle (amount : Nat) (payee : Addr)
  /-- An escrowed payment goes back as credit. -/
  | refund (amount : Nat) (to : Addr)
  /-- A pool share is paid out; `work` names the pool. -/
  | payPot (work : Bool) (amount : Nat) (to : Addr)
  /-- The caller pulls all of its credit. -/
  | withdraw

/-- One call by `caller` at time `t`. `none` is a revert. -/
def step (P : Params) (t : Nat) (caller : Addr) (s : Ledger) : Call → Option Ledger
  | .hold a =>
    if s.held + a ≤ capAt P t then
      some { s with held := s.held + a, balance := s.balance + a }
    else none
  | .settle a payee =>
    if a ≤ s.held then
      let p := split a
      some { s with
        credit := bump (bump s.credit payee (a - p.fee)) P.team p.team
        held := s.held - a
        workPot := s.workPot + p.work
        creatorPot := s.creatorPot + p.creators }
    else none
  | .refund a to =>
    if a ≤ s.held then
      some { s with credit := bump s.credit to a, held := s.held - a }
    else none
  | .payPot true a _ =>
    if a ≤ s.workPot then
      some { s with workPot := s.workPot - a, balance := s.balance - a }
    else none
  | .payPot false a _ =>
    if a ≤ s.creatorPot then
      some { s with creatorPot := s.creatorPot - a, balance := s.balance - a }
    else none
  | .withdraw =>
    some { s with credit := clear s.credit caller,
                  balance := s.balance - s.credit caller }

/-- The sum of `f` over a list of addresses. -/
def sumOn (f : Addr → Nat) : List Addr → Nat
  | [] => 0
  | a :: l => f a + sumOn f l

/-- Solvency: for every set of distinct addresses, their credit together
with everything held and pooled is covered by the balance of the contract, so
every address can pull its credit whatever the others do. -/
def Solvent (s : Ledger) : Prop :=
  ∀ L : List Addr, L.Nodup →
    sumOn s.credit L + s.held + s.workPot + s.creatorPot ≤ s.balance

/-- The ledger at deployment. -/
def Ledger.empty : Ledger := ⟨fun _ => 0, 0, 0, 0, 0⟩

end Formal.Nox
