/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The money of `nox/vyper/src/NoxProofBounty.vy` (spec `PROOF-BOUNTY.md`):
no timelock, guardian or `setJuryFee`, so the jury fee is fixed at
deployment. `payout` is `onVerdict` and `_default` in `proof_judging.vy`,
over `_share` and `_close` in `proof_state.vy`. A poster reward and jury fee are held while the
bounty is open; bonded machines commit and reveal; the jury verdict, or a
judgement with nothing revealed, closes the bounty and credits the reward
and the fee out (`ProofJudging.onVerdict`, `_default`, `_payJurors`).
Credits leave only by `withdrawCredit`, whole. The commitment hash, the bond
locks and the wraps of the seal are not money and are kept as their outcome: a
reveal opens its commitment or not, a panel is sealed or not.

Main results (`BountyInv.lean`, `BountyRun.lean`), for every state a run reaches:
* `bounty_balance` (P14): the balance is the total credit plus what is held.
* `bounty_held` (P15): what is held is the reward and fee of every bounty
  not closed.
* `bounty_cover`: the credit of any set of distinct addresses is within the
  total credit, so every address can withdraw whatever the others do.
* `payout_whole`: a closing credits exactly the reward and the fee, every
  branch, shares and remainders included.
* `closes_once`: a closed bounty never changes again.
-/

import Formal.Nox.Sum

namespace Formal.Nox.Bounty

open Formal.Nox

/-- One day, in seconds: the shortest reveal window. -/
def MIN_REVEAL : Nat := 86400

/-- The jury counts eight vote bits, one per claim. -/
def MAX_CLAIMS : Nat := 8

/-- In a sealed-tests bounty, vote bit 7 says the seal did not open. -/
def SEAL_FAILED_BIT : Nat := 7

/-- Fixed at deployment. `operatorOf` and `ownerOf` are those of the bond. -/
structure Params where
  treasury : Addr
  jury : Addr
  juryFee : Nat
  operatorOf : Nat → Addr
  ownerOf : Nat → Addr

inductive State
  | open_
  | judging
  | closed
  deriving DecidableEq

structure Claim where
  machine : Nat
  revealed : Bool

structure Bounty where
  poster : Addr
  reward : Nat
  fee : Nat
  commitEnd : Nat
  revealEnd : Nat
  state : State
  claims : List Claim
  sealedTests : Bool
  /-- The wraps of the first panel were posted. -/
  panelSealed : Bool

/-- The NOX of the contract: credits, their total, what is held, its balance. -/
structure Money where
  credit : Addr → Nat
  totalCredit : Nat
  held : Nat
  balance : Nat

/-- The bounties, the ids of every bounty ever posted (ghost), the money. -/
structure S where
  bounties : Nat → Option Bounty
  ids : List Nat
  m : Money

def S.empty : S := ⟨fun _ => none, [], ⟨fun _ => 0, 0, 0, 0⟩⟩

def setB (f : Nat → Option Bounty) (id : Nat) (b : Bounty) : Nat → Option Bounty :=
  fun j => if j = id then some b else f j

/-- `EvenSplit.split`: equal shares and the remainder; no one, all left. -/
def evenSplit (x n : Nat) : Nat × Nat := if n = 0 then (0, x) else (x / n, x - x / n * n)

/-- `x` shared equally among `to`, the remainder to `rest`. -/
def shares (to : List Addr) (x : Nat) (rest : Addr) : List (Addr × Nat) :=
  to.map (fun a => (a, (evenSplit x to.length).1)) ++ [(rest, (evenSplit x to.length).2)]

/-- `_credit` out of what is held. -/
def Money.pay (m : Money) (to : Addr) (v : Nat) : Money :=
  { m with credit := bump m.credit to v, totalCredit := m.totalCredit + v, held := m.held - v }

def Money.payAll (m : Money) : List (Addr × Nat) → Money
  | [] => m
  | (a, v) :: ps => (m.pay a v).payAll ps

def revealedOwners (P : Params) (b : Bounty) : List Addr :=
  (b.claims.filter (·.revealed)).map (fun c => P.ownerOf c.machine)

/-- The earliest revealed claim whose bit `i` is set. -/
def firstPass (bit : Nat → Bool) : Nat → List Claim → Option Claim
  | _, [] => none
  | i, c :: cs => if c.revealed && bit i then some c else firstPass bit (i + 1) cs

/-- What a verdict credits (`onVerdict`). -/
def payout (P : Params) (b : Bounty) (failed : Bool) (bit : Nat → Bool) (winners : List Addr) :
    List (Addr × Nat) :=
  let unsealed := b.sealedTests && !b.panelSealed
  if failed && unsealed then (P.treasury, b.fee) :: shares (revealedOwners P b) b.reward P.treasury
  else if failed then [(b.poster, b.reward + b.fee)]
  else shares winners b.fee P.treasury ++
    (if unsealed || (b.sealedTests && bit SEAL_FAILED_BIT) then
      shares (revealedOwners P b) b.reward P.treasury
    else match firstPass bit 0 b.claims with
      | some c => [(P.ownerOf c.machine, b.reward)]
      | none => [(b.poster, b.reward)])

inductive Call
  | post (id reward commitEnd revealEnd : Nat) (sealedTests : Bool)
  | commit (id machine : Nat)
  /-- `opens`: the proof hash and salt open the commitment of the claim. -/
  | reveal (id machine : Nat) (opens : Bool)
  | judge (id : Nat)
  | sealPanel (id : Nat)
  /-- The report of the jury: failed, or the vote bits and the majority jurors. -/
  | verdict (id : Nat) (failed : Bool) (bit : Nat → Bool) (winners : List Addr)
  | withdraw

def markRev (m : Nat) (cs : List Claim) : List Claim :=
  cs.map fun c => if c.machine = m then { c with revealed := true } else c

def closeWith (s : S) (id : Nat) (b : Bounty) (ps : List (Addr × Nat)) : S :=
  { s with bounties := setB s.bounties id { b with state := .closed }, m := s.m.payAll ps }

/-- One call by `c` at time `t`; `none` is a revert. -/
def step (P : Params) (t : Nat) (c : Addr) (s : S) : Call → Option S
  | .post id reward commitEnd revealEnd sealedTests =>
    if (s.bounties id).isNone ∧ t < commitEnd ∧ commitEnd + MIN_REVEAL ≤ revealEnd ∧ 0 < reward then
      some { bounties := setB s.bounties id
               ⟨c, reward, P.juryFee, commitEnd, revealEnd, .open_, [], sealedTests, false⟩
             ids := id :: s.ids
             m := { s.m with held := s.m.held + (reward + P.juryFee)
                             balance := s.m.balance + (reward + P.juryFee) } }
    else none
  | .commit id machine =>
    match s.bounties id with
    | some b =>
      if b.state = .open_ ∧ t < b.commitEnd ∧
          b.claims.length < (if b.sealedTests then SEAL_FAILED_BIT else MAX_CLAIMS) ∧
          P.operatorOf machine = c ∧ machine ∉ b.claims.map (·.machine) then
        some { s with bounties := setB s.bounties id { b with claims := b.claims ++ [⟨machine, false⟩] } }
      else none
    | none => none
  | .reveal id machine opens =>
    match s.bounties id with
    | some b =>
      if b.state = .open_ ∧ b.commitEnd ≤ t ∧ t < b.revealEnd ∧ P.operatorOf machine = c ∧
          b.claims.any (fun cl => cl.machine = machine && !cl.revealed) ∧ opens = true then
        some { s with bounties := setB s.bounties id { b with claims := markRev machine b.claims } }
      else none
    | none => none
  | .judge id =>
    match s.bounties id with
    | some b =>
      if b.state = .open_ ∧ b.revealEnd ≤ t then
        if b.claims.any (·.revealed) then
          some { s with bounties := setB s.bounties id { b with state := .judging } }
        else some (closeWith s id b [(b.poster, b.reward + b.fee)])
      else none
    | none => none
  | .sealPanel id =>
    match s.bounties id with
    | some b =>
      if c = b.poster ∧ b.sealedTests = true ∧ b.state = .judging ∧ b.panelSealed = false then
        some { s with bounties := setB s.bounties id { b with panelSealed := true } }
      else none
    | none => none
  | .verdict id failed bit winners =>
    match s.bounties id with
    | some b =>
      if c = P.jury ∧ b.state = .judging then some (closeWith s id b (payout P b failed bit winners))
      else none
    | none => none
  | .withdraw =>
    if 0 < s.m.credit c then
      some { s with m := { s.m with credit := clear s.m.credit c
                                    totalCredit := s.m.totalCredit - s.m.credit c
                                    balance := s.m.balance - s.m.credit c } }
    else none

/-- The states reachable from deployment, time never running backwards. -/
inductive Reach (P : Params) : Nat → S → Prop
  | init (t : Nat) : Reach P t S.empty
  | step {t t' : Nat} {s s' : S} (c : Addr) (k : Call) :
      Reach P t s → t ≤ t' → step P t' c s k = some s' → Reach P t' s'

end Formal.Nox.Bounty
