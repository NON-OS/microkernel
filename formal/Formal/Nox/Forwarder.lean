/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The proposed `NoxDepositForwarder` (docs/nox/os-contracts.md, piece 6): the
clone the escrow deploys by CREATE2 with salt `orderId`, so an order can be
funded from a fresh address. Anyone may send tokens to an order deposit
address; `fundFrom` funds that order from it, exactly as `fund` funds an
order from the buyer. The balance of the forwarder is `fwd id`. Its address is
not modelled: CREATE2 fixes it from the escrow, the salt and the initcode
hash, so two orders have two addresses while those hashes do not collide.

Results, for every call:
* `fwd_own`: a call changes the deposit balance of no order but its own: a
  deposit to it, or its `fundFrom`.
* `sweep_exact`: `refund` sweep credits exactly what is left at the
  deposit address, never for a delivered order.
* `fundFrom_exact`: `fundFrom` takes exactly the funded amount from that
  order deposit address, and funds the escrow as `fund` does.
* `fwd_inv`, `fwd_solv`: every call keeps the escrow invariant and its
  ledger solvency, so `held_exact`, `never_stuck`, `refund_whole` and
  `settles_once` hold with the forwarder.
-/

import Formal.Nox.EscrowRun

namespace Formal.Nox.Forwarder

open Formal.Nox Formal.Nox.Escrow

structure FE where
  e : Esc
  fwd : Nat → Nat

def addF (f : Nat → Nat) (id v : Nat) : Nat → Nat := fun j => if j = id then f j + v else f j

def subF (f : Nat → Nat) (id v : Nat) : Nat → Nat := fun j => if j = id then f j - v else f j

inductive Call
  /-- Tokens sent to `id` deposit address. -/
  | deposit (id amount : Nat)
  /-- `fundFrom(T, amount)`: the order funded from its deposit address. -/
  | fundFrom (id amount deadline : Nat) (payee refundTo : Addr)
  /-- `refund` sweep: what is left at `id` deposit address credited to
      `to`, unless the order is delivered. -/
  | sweep (id : Nat) (to : Addr)
  /-- Any escrow call. -/
  | esc (k : Escrow.Call)

/-- Whether an order is delivered, the one state a sweep refuses. -/
def isDelivered : Option Order → Bool
  | some o => match o.status with
    | .delivered _ => true
    | _ => false
  | none => false

/-- The ledger with `v` tokens come in and credited to `to`. -/
def creditIn (L : Ledger) (to : Addr) (v : Nat) : Ledger :=
  { L with credit := bump L.credit to v, balance := L.balance + v }

def step (P : Params) (t : Nat) (c : Addr) (s : FE) : Call → Option FE
  | .deposit id amount => some { s with fwd := addF s.fwd id amount }
  | .fundFrom id amount deadline payee refundTo =>
    if amount ≤ s.fwd id then
      (Escrow.step P t c s.e (.fund id amount deadline payee refundTo)).map fun e' =>
        { e := e', fwd := subF s.fwd id amount }
    else none
  | .sweep id to =>
    if 0 < s.fwd id ∧ isDelivered (s.e.orders id) = false then
      some { e := { s.e with led := creditIn s.e.led to (s.fwd id) }, fwd := subF s.fwd id (s.fwd id) }
    else none
  | .esc k => (Escrow.step P t c s.e k).map fun e' => { s with e := e' }

theorem map_ok {α β : Type} {f : α → β} {x : Option α} {y : β} (h : x.map f = some y) :
    ∃ a, x = some a ∧ f a = y := by
  cases x with
  | none => cases h
  | some a => exact ⟨a, rfl, Option.some.inj h⟩

/-- **A deposit address funds only its own order.** -/
theorem fwd_own {P : Params} {t : Nat} {c : Addr} {s s' : FE} {k : Call} {j : Nat}
    (h : step P t c s k = some s')
    (hj : ∀ a, k ≠ .deposit j a) (hf : ∀ a d p r, k ≠ .fundFrom j a d p r)
    (hw : ∀ r, k ≠ .sweep j r) : s'.fwd j = s.fwd j := by
  cases k with
  | deposit id amount =>
    simp only [step, Option.some.injEq] at h; subst h
    have : id ≠ j := fun e => hj amount (by rw [e])
    simp [addF, Ne.symm this]
  | fundFrom id amount deadline payee refundTo =>
    simp only [step] at h
    split at h
    · obtain ⟨e', -, rfl⟩ := map_ok h
      have : id ≠ j := fun e => hf amount deadline payee refundTo (by rw [e])
      simp [subF, Ne.symm this]
    · cases h
  | sweep id to =>
    simp only [step] at h
    split at h
    · cases h
      have : id ≠ j := fun e => hw to (by rw [e])
      simp [subF, Ne.symm this]
    · cases h
  | esc k =>
    simp only [step] at h
    obtain ⟨e', -, rfl⟩ := map_ok h; rfl

/-- **`fundFrom` takes exactly what it funds.** -/
theorem fundFrom_exact {P : Params} {t : Nat} {c : Addr} {s s' : FE} {id amount deadline : Nat}
    {payee refundTo : Addr} (h : step P t c s (.fundFrom id amount deadline payee refundTo) = some s') :
    s'.fwd id + amount = s.fwd id ∧
      Escrow.step P t c s.e (.fund id amount deadline payee refundTo) = some s'.e := by
  simp only [step] at h
  split at h
  · rename_i hle
    obtain ⟨e', he, rfl⟩ := map_ok h
    refine ⟨?_, he⟩
    show (if id = id then s.fwd id - amount else s.fwd id) + amount = s.fwd id
    rw [if_pos rfl]
    omega
  · cases h

/-- **The escrow invariant holds with the forwarder.** -/
theorem fwd_inv {P : Params} {t : Nat} {c : Addr} {s s' : FE} {k : Call} (I : Inv s.e)
    (h : step P t c s k = some s') : Inv s'.e := by
  cases k with
  | deposit id amount => simp only [step, Option.some.injEq] at h; subst h; exact I
  | fundFrom id amount deadline payee refundTo => exact step_inv I (fundFrom_exact h).2
  | sweep id to =>
    simp only [step] at h
    split at h
    · cases h; obtain ⟨hnd, hmem, hh⟩ := I; exact ⟨hnd, hmem, hh⟩
    · cases h
  | esc k =>
    simp only [step] at h
    obtain ⟨e', he, rfl⟩ := map_ok h
    exact step_inv I he

theorem fwd_solv {P : Params} {t : Nat} {c : Addr} {s s' : FE} {k : Call} (hs : Solvent s.e.led)
    (h : step P t c s k = some s') : Solvent s'.e.led := by
  cases k with
  | deposit id amount => simp only [step, Option.some.injEq] at h; subst h; exact hs
  | fundFrom id amount deadline payee refundTo => exact step_solv hs (fundFrom_exact h).2
  | sweep id to =>
    simp only [step] at h
    split at h
    · cases h
      intro L hL
      have b := sumOn_bump s.e.led.credit to (s.fwd id) L hL
      have a := hs L hL
      show sumOn (bump s.e.led.credit to (s.fwd id)) L + s.e.led.held + s.e.led.workPot +
        s.e.led.creatorPot ≤ s.e.led.balance + s.fwd id
      omega
    · cases h
  | esc k =>
    simp only [step] at h
    obtain ⟨e', he, rfl⟩ := map_ok h
    exact step_solv hs he

/-- **A sweep credits exactly what was left**, and empties the address. -/
theorem sweep_exact {P : Params} {t : Nat} {c : Addr} {s s' : FE} {id : Nat} {to : Addr}
    (h : step P t c s (.sweep id to) = some s') :
    s'.e.led.credit to = s.e.led.credit to + s.fwd id ∧ s'.fwd id = 0 ∧
      s'.e.led.held = s.e.led.held ∧ s'.e.orders = s.e.orders := by
  simp only [step] at h
  split at h
  · cases h; simp [creditIn, bump, subF]
  · cases h

#print axioms sweep_exact
#print axioms fwd_own
#print axioms fundFrom_exact
#print axioms fwd_inv
#print axioms fwd_solv

end Formal.Nox.Forwarder
