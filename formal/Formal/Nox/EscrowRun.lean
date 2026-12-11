/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The guarantees of the escrow (`Formal.Nox.Escrow`), over every reachable state:
solvency through the ledger, held funds exactly the open orders, a refund
of the whole amount with no fee, and each order settling once.
-/

import Formal.Nox.EscrowInv

namespace Formal.Nox.Escrow

open Formal.Nox

/-- **Held funds are the open orders**, in every reachable state. -/
theorem held_exact {P : Params} {t : Nat} {e : Esc} (h : Reach P t e) : Inv e := by
  induction h with
  | init => exact ⟨List.nodup_nil, fun _ => by simp [Esc.empty], rfl⟩
  | step _ _ _ _ hk ih => exact step_inv ih hk

/-- **The ledger stays solvent**, in every reachable state. -/
theorem esc_solvent {P : Params} {t : Nat} {e : Esc} (h : Reach P t e) : Solvent e.led := by
  induction h with
  | init => intro L _; simp [Esc.empty, Ledger.empty]; induction L <;> simp_all [sumOn]
  | step _ _ _ _ hk ih => exact step_solv ih hk

/-- **An open order is always payable**: its amount is within what the
    ledger holds, so its release or refund never reverts for want of funds. -/
theorem never_stuck {P : Params} {t : Nat} {e : Esc} {id : Nat} {o : Order}
    (h : Reach P t e) (ho : e.orders id = some o) (hopen : openAmt (some o) = o.amount) :
    o.amount ≤ e.led.held := by
  obtain ⟨hnd, hmem, hh⟩ := held_exact h
  have hid : id ∈ e.ids := (hmem id).1 (by rw [ho]; rfl)
  have := openAmt_le e hnd id hid
  rw [ho, hopen] at this; rw [hh]; exact this

theorem move_led {P : Params} {t : Nat} {c : Addr} {e e' : Esc} {id : Nat} {o : Order}
    {st : Status} {k : Formal.Nox.Call} (h : move P t c e id o st k = some e') :
    Formal.Nox.step P t c e.led k = some e'.led ∧
      e'.orders = setO e.orders id { o with status := st } := by
  unfold move at h
  cases eL : Formal.Nox.step P t c e.led k with
  | none => rw [eL] at h; cases h
  | some L => rw [eL] at h; simp only [Option.map_some'] at h; cases h; exact ⟨rfl, rfl⟩

/-- **A refund pays the whole amount**: a refund, or a won dispute, credits
    `refundTo` with the amount of the order, takes no fee and leaves the pools
    and the balance alone. -/
theorem refund_whole {P : Params} {t : Nat} {c : Addr} {e e' : Esc} {id : Nat} {o : Order}
    {valid : Bool} (ho : e.orders id = some o)
    (h : step P t c e (.refund id) = some e' ∨ step P t c e (.dispute id valid) = some e') :
    e'.led.credit = bump e.led.credit o.refundTo o.amount ∧ e'.led.held = e.led.held - o.amount ∧
      e'.led.workPot = e.led.workPot ∧ e'.led.creatorPot = e.led.creatorPot ∧
      e'.led.balance = e.led.balance := by
  have fin : Formal.Nox.step P t c e.led (.refund o.amount o.refundTo) = some e'.led →
      e'.led.credit = bump e.led.credit o.refundTo o.amount ∧ e'.led.held = e.led.held - o.amount ∧
        e'.led.workPot = e.led.workPot ∧ e'.led.creatorPot = e.led.creatorPot ∧
        e'.led.balance = e.led.balance := by
    intro eL
    simp only [Formal.Nox.step] at eL
    split at eL
    · rw [← Option.some.inj eL]; exact ⟨rfl, rfl, rfl, rfl, rfl⟩
    · cases eL
  rcases h with h | h <;> simp only [step, ho] at h
  · split at h
    · exact fin (move_led h).1
    · cases h
  · split at h
    · split at h
      · exact fin (move_led h).1
      · cases h
    · cases h

/-- **An order settles once**: a released or refunded order is the same
    after every call. -/
theorem settles_once {P : Params} {t : Nat} {c : Addr} {e e' : Esc} {k : Call} {id : Nat}
    {o : Order} (ho : e.orders id = some o) (hfin : o.status = .released ∨ o.status = .refunded)
    (h : step P t c e k = some e') : e'.orders id = some o := by
  have keep : ∀ {j : Nat} (X : Order), j ≠ id → setO e.orders j X id = some o := by
    intro j X hj; unfold setO; rw [if_neg (Ne.symm hj)]; exact ho
  have ne : ∀ {j : Nat} {o' : Order}, e.orders j = some o' →
      ¬ (o'.status = .released ∨ o'.status = .refunded) → j ≠ id := by
    intro j o' hj hs hji; subst hji; rw [ho] at hj; cases hj; exact hs hfin
  cases k with
  | fund j amount payee refundTo =>
    simp only [step] at h
    split at h
    · rename_i hc
      cases eL : Formal.Nox.step P t c e.led (.hold amount) with
      | none => rw [eL] at h; cases h
      | some L =>
        rw [eL] at h; simp only [Option.map_some'] at h; cases h
        exact keep _ fun hji => by subst hji; rw [ho] at hc; cases hc.1
    · cases h
  | deliver j =>
    simp only [step] at h
    split at h
    · rename_i o' ho'
      split at h
      · rename_i hc; cases h
        exact keep _ (ne ho' (by rw [hc.1]; simp))
      · cases h
    · cases h
  | release j =>
    simp only [step] at h
    split at h
    · rename_i o' ho'
      split at h
      · rename_i d hd
        split at h
        · rw [(move_led h).2]; exact keep _ (ne ho' (by rw [hd]; simp))
        · cases h
      · cases h
    · cases h
  | refund j =>
    simp only [step] at h
    split at h
    · rename_i o' ho'
      split at h
      · rename_i hc
        rw [(move_led h).2]; exact keep _ (ne ho' (by rw [hc.1]; simp))
      · cases h
    · cases h
  | dispute j valid =>
    simp only [step] at h
    split at h
    · rename_i o' ho'
      split at h
      · rename_i d hd
        split at h
        · rw [(move_led h).2]; exact keep _ (ne ho' (by rw [hd]; simp))
        · cases h
      · cases h
    · cases h
  | withdraw =>
    simp only [step] at h
    cases eL : Formal.Nox.step P t c e.led .withdraw with
    | none => rw [eL] at h; cases h
    | some L => rw [eL] at h; simp only [Option.map_some'] at h; cases h; exact ho

#print axioms held_exact
#print axioms esc_solvent
#print axioms never_stuck
#print axioms refund_whole
#print axioms settles_once

end Formal.Nox.Escrow
