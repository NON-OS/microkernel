/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The proposed `NoxChunkEscrow` (docs/nox/os-contracts.md, piece 6), not yet
written: an order book over the settlement ledger it reuses
(settle_ledger.vy). A buyer funds an order, which the ledger holds; the
seller delivers the key before the deadline of the order, at most `MAX_DELIVERY`
after funding; after
`DISPUTE_WINDOW` anyone releases it, and the ledger settles it to the payee
with the 10% fee split; a valid chunk dispute inside the window marks the
order disputed, and `refund` of a disputed order, or of one not delivered by
its deadline, credits the whole amount to the committed `refundTo`. Payouts are credits, pulled through the ledger `withdraw`. The
the slash of the bond on a dispute is that of the bond contract, outside this model.

Main results (`EscrowRun.lean`), for every state a run reaches:
* `esc_solvent`: the ledger stays solvent (from `step_solvent`).
* `held_exact`: what the ledger holds is exactly the open orders' amounts.
* `never_stuck`: so a release or refund of an open order never reverts for
  want of funds.
* `refund_whole`: a refund credits the whole amount to `refundTo`, with no
  fee.
* `settles_once`: a released or refunded order never changes again.
-/

import Formal.Nox.Solvency

namespace Formal.Nox.Escrow

open Formal.Nox

/-- Seven days, in seconds: the deadline of the seller to deliver the key. -/
def MAX_DELIVERY : Nat := 604800

/-- Three days, in seconds: the window of the buyer to dispute a chunk. -/
def DISPUTE_WINDOW : Nat := 259200

inductive Status
  | funded
  | delivered (at_ : Nat)
  | released
  | refunded
  /-- A chunk proven bad: the amount stays held until `refund`. -/
  | disputed
  deriving DecidableEq

structure Order where
  amount : Nat
  payee : Addr
  refundTo : Addr
  fundedAt : Nat
  /-- The terms' delivery deadline, within `MAX_DELIVERY` of funding. -/
  deadline : Nat
  status : Status

/-- The escrow: its orders, the ledger it settles through, and, as ghost
    state, the ids of every order ever funded. -/
structure Esc where
  orders : Nat → Option Order
  ids : List Nat
  led : Ledger

def Esc.empty : Esc := ⟨fun _ => none, [], Ledger.empty⟩

def setO (f : Nat → Option Order) (id : Nat) (o : Order) : Nat → Option Order :=
  fun j => if j = id then some o else f j

inductive Call
  | fund (id amount deadline : Nat) (payee refundTo : Addr)
  | deliver (id : Nat)
  | release (id : Nat)
  | refund (id : Nat)
  /-- A chunk dispute; `valid` is whether the on-chain check of the chunk
      (the keystream, the leaf and both Merkle paths) finds it fails its
      hash. -/
  | dispute (id : Nat) (valid : Bool)
  | withdraw

/-- `o` with status `st`, with the ledger move `k`. -/
def move (P : Params) (t : Nat) (c : Addr) (e : Esc) (id : Nat) (o : Order) (st : Status)
    (k : Formal.Nox.Call) : Option Esc :=
  (Formal.Nox.step P t c e.led k).map fun L => { e with orders := setO e.orders id { o with status := st }, led := L }

/-- One call by `c` at time `t`; `none` is a revert. -/
def step (P : Params) (t : Nat) (c : Addr) (e : Esc) : Call → Option Esc
  | .fund id amount deadline payee refundTo =>
    if (e.orders id).isNone ∧ 0 < amount ∧ t ≤ deadline ∧ deadline ≤ t + MAX_DELIVERY then
      (Formal.Nox.step P t c e.led (.hold amount)).map fun L =>
        { orders := setO e.orders id ⟨amount, payee, refundTo, t, deadline, .funded⟩, ids := id :: e.ids,
          led := L }
    else none
  | .deliver id =>
    match e.orders id with
    | some o =>
      if o.status = .funded ∧ c = o.payee ∧ t ≤ o.deadline then
        some { e with orders := setO e.orders id { o with status := .delivered t } }
      else none
    | none => none
  | .release id =>
    match e.orders id with
    | some o =>
      match o.status with
      | .delivered d =>
        if d + DISPUTE_WINDOW < t then move P t c e id o .released (.settle o.amount o.payee) else none
      | _ => none
    | none => none
  | .refund id =>
    match e.orders id with
    | some o =>
      if (o.status = .funded ∧ o.deadline < t) ∨ o.status = .disputed then
        move P t c e id o .refunded (.refund o.amount o.refundTo)
      else none
    | none => none
  | .dispute id valid =>
    match e.orders id with
    | some o =>
      match o.status with
      | .delivered d =>
        if valid = true ∧ t ≤ d + DISPUTE_WINDOW then
          some { e with orders := setO e.orders id { o with status := .disputed } }
        else none
      | _ => none
    | none => none
  | .withdraw => (Formal.Nox.step P t c e.led .withdraw).map fun L => { e with led := L }

/-- The states reachable from deployment, time never running backwards. -/
inductive Reach (P : Params) : Nat → Esc → Prop
  | init : Reach P P.genesis Esc.empty
  | step {t t' : Nat} {e e' : Esc} (c : Addr) (k : Call) :
      Reach P t e → t ≤ t' → step P t' c e k = some e' → Reach P t' e'

end Formal.Nox.Escrow
