/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Purchases and their contests, as `settle_orders.vy` and the order half of
`settle_disputes.vy` move money through the settlement ledger. `buy` holds
the price and settles it at once to the payout address of the listing; an
escrowed purchase holds it until the buyer confirms, anyone collects after
`DELIVERY_WINDOW`, or a contest is decided. A contest, by the buyer inside
the window, holds the jury fee too. The verdict pays the jurors who voted
with it (`_pay_jurors`: equal shares, the remainder to the team; since
review T1b the code sends that remainder, and a fee with no winner, to the
unspendable DEAD address instead, so the `team` the model credits there
stands for an address outside the set that never acts), then pays
the order if the delivery holds and refunds the buyer if not; a failed jury
refunds the fee and the price. The slash of the seller is that of the bond contract,
outside this model, as are the listing open-order count and the work
the juror units of the pool, which move no NOX.

Main results (`OrdersInv.lean`, `OrdersRun.lean`), for every state a run
reaches:
* `orders_solvent`: the ledger stays solvent.
* `orders_held`: what the ledger holds is exactly the price of every held
  order and the price and jury fee of every contested one.
* `refund_whole`: a refunded order credits its buyer the whole price, and
  the fee too when the jury failed, with no fee taken.
* `closes_once`: a paid or refunded order never changes again; in
  particular a paid order has no refund.
-/

import Formal.Nox.Solvency

namespace Formal.Nox.Orders

open Formal.Nox

/-- Three days, in seconds. -/
def DELIVERY_WINDOW : Nat := 259200

/-- Fixed at deployment: the ledger parameters, the jury and its fee. -/
structure Imm where
  P : Params
  jury : Addr
  juryFee : Nat

inductive State
  | held
  | contested
  | paid
  | refunded
  deriving DecidableEq

structure Order where
  buyer : Addr
  payout : Addr
  price : Nat
  heldUntil : Nat
  state : State
  /-- The jury fee the contest holds; 0 until contested. -/
  fee : Nat

/-- The orders, the ids of every order placed (ghost), the ledger. -/
structure Book where
  orders : Nat → Option Order
  ids : List Nat
  led : Ledger

def Book.empty : Book := ⟨fun _ => none, [], Ledger.empty⟩

def setO (f : Nat → Option Order) (id : Nat) (o : Order) : Nat → Option Order :=
  fun j => if j = id then some o else f j

/-- `v` credited to each of `ws`. -/
def creditAll (f : Addr → Nat) : List Addr → Nat → Addr → Nat
  | [], _ => f
  | w :: ws, v => creditAll (bump f w v) ws v

/-- `_pay_jurors`: the fee leaves what is held, an equal share to each
    winner, the remainder, or all of it with no winner, to the team (since
    review T1b, the DEAD address in the code: see the header). -/
def payJury (team : Addr) (fee : Nat) (ws : List Addr) (L : Ledger) : Option Ledger :=
  if fee ≤ L.held then
    let share := if ws.length = 0 then 0 else fee / ws.length
    some { L with held := L.held - fee,
                  credit := bump (creditAll L.credit ws share) team (fee - share * ws.length) }
  else none

inductive Call
  | buy (id price : Nat) (payout : Addr)
  | buyEscrowed (id price : Nat) (payout : Addr)
  | confirm (id : Nat)
  | collect (id : Nat)
  | contest (id : Nat)
  /-- The report of the jury: failed, whether the delivery holds, the winners. -/
  | verdict (id : Nat) (failed holds : Bool) (winners : List Addr)
  | withdraw

/-- The ledger moves of a call, in order. -/
def moves (I : Imm) (t : Nat) (c : Addr) : List Formal.Nox.Call → Ledger → Option Ledger
  | [], L => some L
  | k :: ks, L => (Formal.Nox.step I.P t c L k).bind (moves I t c ks)

def place (b : Book) (id : Nat) (o : Order) (L : Ledger) : Book :=
  { orders := setO b.orders id o, ids := id :: b.ids, led := L }

def put (b : Book) (id : Nat) (o : Order) (L : Ledger) : Book :=
  { b with orders := setO b.orders id o, led := L }

/-- One call by `c` at time `t`; `none` is a revert. -/
def step (I : Imm) (t : Nat) (c : Addr) (b : Book) : Call → Option Book
  | .buy id price payout =>
    if (b.orders id).isNone then
      (moves I t c [.hold price, .settle price payout] b.led).map
        (place b id ⟨c, payout, price, 0, .paid, 0⟩)
    else none
  | .buyEscrowed id price payout =>
    if (b.orders id).isNone then
      (moves I t c [.hold price] b.led).map
        (place b id ⟨c, payout, price, t + DELIVERY_WINDOW, .held, 0⟩)
    else none
  | .confirm id =>
    match b.orders id with
    | some o =>
      if c = o.buyer ∧ o.state = .held then
        (moves I t c [.settle o.price o.payout] b.led).map (put b id { o with state := .paid })
      else none
    | none => none
  | .collect id =>
    match b.orders id with
    | some o =>
      if o.state = .held ∧ o.heldUntil ≤ t then
        (moves I t c [.settle o.price o.payout] b.led).map (put b id { o with state := .paid })
      else none
    | none => none
  | .contest id =>
    match b.orders id with
    | some o =>
      if c = o.buyer ∧ o.state = .held ∧ t < o.heldUntil then
        (moves I t c [.hold I.juryFee] b.led).map
          (put b id { o with state := .contested, fee := I.juryFee })
      else none
    | none => none
  | .verdict id failed holds winners =>
    match b.orders id with
    | some o =>
      if c = I.jury ∧ o.state = .contested then
        if failed then
          (moves I t c [.refund o.fee o.buyer, .refund o.price o.buyer] b.led).map
            (put b id { o with state := .refunded })
        else
          ((payJury I.P.team o.fee winners b.led).bind
            (moves I t c [if holds then .settle o.price o.payout else .refund o.price o.buyer])).map
            (put b id { o with state := if holds then .paid else .refunded })
      else none
    | none => none
  | .withdraw => (Formal.Nox.step I.P t c b.led .withdraw).map fun L => { b with led := L }

/-- The states reachable from deployment, time never running backwards. -/
inductive Reach (I : Imm) : Nat → Book → Prop
  | init : Reach I I.P.genesis Book.empty
  | step {t t' : Nat} {b b' : Book} (c : Addr) (k : Call) :
      Reach I t b → t ≤ t' → step I t' c b k = some b' → Reach I t' b'

end Formal.Nox.Orders
