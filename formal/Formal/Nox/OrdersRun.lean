/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The guarantees of purchases and their contests (`Formal.Nox.Orders`) over
every reachable state: solvency, held funds exactly the open orders, a
whole refund, and each order closing once.
-/

import Formal.Nox.OrdersInv

namespace Formal.Nox.Orders

open Formal.Nox

theorem mv_hold {I : Imm} {t : Nat} {c : Addr} {a : Nat} {L L' : Ledger}
    (h : moves I t c [.hold a] L = some L') : L'.held = L.held + a := by
  obtain ⟨M, e, r⟩ := moves_cons h; rw [moves_nil r]; exact held_hold e

theorem mv_out {I : Imm} {t : Nat} {c : Addr} {k : Formal.Nox.Call} {a : Nat} {L L' : Ledger}
    (hk : (∃ p, k = .settle a p) ∨ (∃ p, k = .refund a p))
    (h : moves I t c [k] L = some L') : L'.held + a = L.held := by
  obtain ⟨M, e, r⟩ := moves_cons h; rw [moves_nil r]
  have := Formal.Nox.Escrow.led_held e
  rcases hk with ⟨p, rfl⟩ | ⟨p, rfl⟩
  · obtain ⟨h1, h2⟩ := this.1 _ _ rfl; omega
  · obtain ⟨h1, h2⟩ := this.2.1 _ _ rfl; omega

theorem mv_two {I : Imm} {t : Nat} {c : Addr} {k1 k2 : Formal.Nox.Call} {L L' : Ledger}
    (h : moves I t c [k1, k2] L = some L') :
    ∃ M, moves I t c [k1] L = some M ∧ moves I t c [k2] M = some L' := by
  obtain ⟨M, e, r⟩ := moves_cons h
  exact ⟨M, by simp [moves, e], r⟩

theorem map_ok {α β : Type} {f : α → β} {x : Option α} {y : β} (h : x.map f = some y) :
    ∃ a, x = some a ∧ f a = y := by
  cases x with
  | none => cases h
  | some a => exact ⟨a, rfl, Option.some.inj h⟩

theorem ite_ok {α : Type} {p : Prop} [Decidable p] {x : Option α} {y : α}
    (h : (if p then x else none) = some y) : p ∧ x = some y := by
  by_cases hp : p
  · rw [if_pos hp] at h; exact ⟨hp, h⟩
  · rw [if_neg hp] at h; cases h

theorem match_ok {α : Type} {o : Option Order} {k : Order → Option α} {y : α}
    (h : (match o with | some x => k x | none => none) = some y) : ∃ x, o = some x ∧ k x = some y := by
  cases o with
  | none => cases h
  | some x => exact ⟨x, rfl, h⟩

theorem payJury_held {team : Addr} {fee : Nat} {ws : List Addr} {L L' : Ledger}
    (h : payJury team fee ws L = some L') : L'.held + fee = L.held := by
  unfold payJury at h
  split at h
  · rename_i hle; cases h; simp only; omega
  · cases h

/-- **Every call keeps the invariant.** -/
theorem step_inv {I : Imm} {t : Nat} {c : Addr} {b b' : Book} {k : Call} (V : Inv b)
    (h : step I t c b k = some b') : Inv b' := by
  cases k with
  | buy id price payout =>
    obtain ⟨hn, h⟩ := ite_ok h
    obtain ⟨L, e, rfl⟩ := map_ok h
    obtain ⟨M, e1, e2⟩ := mv_two e
    have := mv_hold e1; have := mv_out (Or.inl ⟨payout, rfl⟩) e2
    exact place_inv V hn (by simp only [openAmt]; omega)
  | buyEscrowed id price payout =>
    obtain ⟨hn, h⟩ := ite_ok h
    obtain ⟨L, e, rfl⟩ := map_ok h
    exact place_inv V hn (by simp only [openAmt]; exact mv_hold e)
  | confirm id =>
    obtain ⟨o, ho, h⟩ := match_ok h
    obtain ⟨hc, h⟩ := ite_ok h
    obtain ⟨L, e, rfl⟩ := map_ok h
    have := mv_out (Or.inl ⟨o.payout, rfl⟩) e
    exact put_inv V ho (by simp only [openAmt, hc.2]; omega)
  | collect id =>
    obtain ⟨o, ho, h⟩ := match_ok h
    obtain ⟨hc, h⟩ := ite_ok h
    obtain ⟨L, e, rfl⟩ := map_ok h
    have := mv_out (Or.inl ⟨o.payout, rfl⟩) e
    exact put_inv V ho (by simp only [openAmt, hc.1]; omega)
  | contest id =>
    obtain ⟨o, ho, h⟩ := match_ok h
    obtain ⟨hc, h⟩ := ite_ok h
    obtain ⟨L, e, rfl⟩ := map_ok h
    have := mv_hold e
    exact put_inv V ho (by simp only [openAmt, hc.2.1]; omega)
  | verdict id failed holds winners =>
    obtain ⟨o, ho, h⟩ := match_ok h
    obtain ⟨hc, h⟩ := ite_ok h
    cases failed with
    | true =>
      simp only [if_true] at h
      obtain ⟨L, e, rfl⟩ := map_ok h
      obtain ⟨M, e1, e2⟩ := mv_two e
      have := mv_out (Or.inr ⟨o.buyer, rfl⟩) e1
      have := mv_out (Or.inr ⟨o.buyer, rfl⟩) e2
      exact put_inv V ho (by simp only [openAmt, hc.2]; omega)
    | false =>
      simp only [Bool.false_eq_true, if_false] at h
      obtain ⟨L, e, rfl⟩ := map_ok h
      cases ej : payJury I.P.team o.fee winners b.led with
      | none => rw [ej] at e; cases e
      | some M =>
        rw [ej] at e
        have hj := payJury_held ej
        try simp only [Option.bind_some] at e
        cases holds with
        | true =>
          have := mv_out (Or.inl ⟨o.payout, rfl⟩) e
          exact put_inv V ho (by simp only [openAmt, hc.2, if_true]; omega)
        | false =>
          have := mv_out (Or.inr ⟨o.buyer, rfl⟩) e
          exact put_inv V ho (by simp only [openAmt, hc.2, Bool.false_eq_true, if_false]; omega)
  | withdraw =>
    simp only [step] at h
    obtain ⟨L, e, rfl⟩ := map_ok h
    obtain ⟨hnd, hmem, hh⟩ := V
    exact ⟨hnd, hmem, by show L.held = _; rw [(Formal.Nox.Escrow.led_held e).2.2 rfl, hh]; rfl⟩

/-- **Every call keeps the ledger solvent.** -/
theorem step_solv {I : Imm} {t : Nat} {c : Addr} {b b' : Book} {k : Call}
    (hs : Solvent b.led) (h : step I t c b k = some b') : Solvent b'.led := by
  cases k with
  | buy id price payout =>
    obtain ⟨-, h⟩ := ite_ok h; obtain ⟨L, e, rfl⟩ := map_ok h; exact moves_solvent hs e
  | buyEscrowed id price payout =>
    obtain ⟨-, h⟩ := ite_ok h; obtain ⟨L, e, rfl⟩ := map_ok h; exact moves_solvent hs e
  | confirm id =>
    obtain ⟨o, -, h⟩ := match_ok h; obtain ⟨-, h⟩ := ite_ok h
    obtain ⟨L, e, rfl⟩ := map_ok h; exact moves_solvent hs e
  | collect id =>
    obtain ⟨o, -, h⟩ := match_ok h; obtain ⟨-, h⟩ := ite_ok h
    obtain ⟨L, e, rfl⟩ := map_ok h; exact moves_solvent hs e
  | contest id =>
    obtain ⟨o, -, h⟩ := match_ok h; obtain ⟨-, h⟩ := ite_ok h
    obtain ⟨L, e, rfl⟩ := map_ok h; exact moves_solvent hs e
  | verdict id failed holds winners =>
    obtain ⟨o, -, h⟩ := match_ok h; obtain ⟨-, h⟩ := ite_ok h
    cases failed with
    | true =>
      simp only [if_true] at h
      obtain ⟨L, e, rfl⟩ := map_ok h; exact moves_solvent hs e
    | false =>
      simp only [Bool.false_eq_true, if_false] at h
      obtain ⟨L, e, rfl⟩ := map_ok h
      cases ej : payJury I.P.team o.fee winners b.led with
      | none => rw [ej] at e; cases e
      | some M =>
        rw [ej] at e
        try simp only [Option.bind_some] at e
        exact moves_solvent (payJury_ok hs ej).1 e
  | withdraw =>
    simp only [step] at h
    obtain ⟨L, e, rfl⟩ := map_ok h
    exact step_solvent hs e

theorem reach_inv {I : Imm} {t : Nat} {b : Book} (h : Reach I t b) : Inv b ∧ Solvent b.led := by
  induction h with
  | init =>
    refine ⟨⟨List.nodup_nil, fun _ => by simp [Book.empty], rfl⟩, fun L _ => ?_⟩
    simp [Book.empty, Ledger.empty]; induction L <;> simp_all [sumOn]
  | step _ _ _ _ hk ih => exact ⟨step_inv ih.1 hk, step_solv ih.2 hk⟩

/-- **The ledger stays solvent.** -/
theorem orders_solvent {I : Imm} {t : Nat} {b : Book} (h : Reach I t b) : Solvent b.led :=
  (reach_inv h).2

/-- **Held funds are the open orders**: every held order price and every
    contested order price and jury fee, nothing else. -/
theorem orders_held {I : Imm} {t : Nat} {b : Book} (h : Reach I t b) : b.led.held = heldBy b :=
  (reach_inv h).1.2.2

theorem creditAll_mono (ws : List Addr) (v : Nat) :
    ∀ (f : Addr → Nat) (x : Addr), f x ≤ creditAll f ws v x := by
  induction ws with
  | nil => intro f x; exact Nat.le_refl _
  | cons w ws ih =>
    intro f x
    have := ih (bump f w v) x
    have : f x ≤ bump f w v x := by unfold bump; split <;> omega
    simp only [creditAll]; omega

theorem payJury_mono {team : Addr} {fee : Nat} {ws : List Addr} {L L' : Ledger}
    (h : payJury team fee ws L = some L') (x : Addr) : L.credit x ≤ L'.credit x := by
  unfold payJury at h
  split at h
  · cases h
    have := creditAll_mono ws (if ws.length = 0 then 0 else fee / ws.length) L.credit x
    simp only [bump]; split <;> omega
  · cases h

theorem refund_credit {I : Imm} {t : Nat} {c : Addr} {a : Nat} {to : Addr} {L L' : Ledger}
    (h : moves I t c [.refund a to] L = some L') : L'.credit = bump L.credit to a := by
  obtain ⟨M, e, r⟩ := moves_cons h; rw [moves_nil r]
  simp only [Formal.Nox.step] at e
  split at e
  · rw [← Option.some.inj e]
  · cases e

/-- **A refund is whole.** A verdict that refunds a contested order credits
    its buyer at least the whole price on top of what the buyer had, and
    exactly the price and the jury fee when the jury failed. -/
theorem refund_whole {I : Imm} {t : Nat} {c : Addr} {b b' : Book} {id : Nat} {o : Order}
    {failed holds : Bool} {ws : List Addr} (ho : b.orders id = some o)
    (h : step I t c b (.verdict id failed holds ws) = some b') (href : holds = false ∨ failed = true) :
    b.led.credit o.buyer + o.price ≤ b'.led.credit o.buyer ∧
      (failed = true → b'.led.credit o.buyer = b.led.credit o.buyer + o.fee + o.price) := by
  simp only [step, ho] at h
  obtain ⟨-, h⟩ := ite_ok h
  cases failed with
  | true =>
    simp only [if_true] at h
    obtain ⟨L, e, rfl⟩ := map_ok h
    obtain ⟨M, e1, e2⟩ := mv_two e
    have c1 := refund_credit e1; have c2 := refund_credit e2
    have eq : L.credit o.buyer = b.led.credit o.buyer + o.fee + o.price := by
      rw [c2, c1]; simp [bump]; try omega
    exact ⟨by show _ ≤ L.credit o.buyer; omega, fun _ => eq⟩
  | false =>
    simp only [Bool.false_eq_true, if_false] at h
    obtain ⟨L, e, rfl⟩ := map_ok h
    have hf : holds = false := by rcases href with h1 | h1; exact h1; cases h1
    subst hf
    cases ej : payJury I.P.team o.fee ws b.led with
    | none => rw [ej] at e; cases e
    | some M =>
      rw [ej] at e
      try simp only [Option.bind_some] at e
      have c1 := refund_credit e
      have m := payJury_mono ej o.buyer
      refine ⟨?_, fun h => by cases h⟩
      show _ ≤ L.credit o.buyer
      rw [c1]; simp [bump]; omega

/-- **An order closes once**: a paid or refunded order is the same after
    every call, so a paid order is never refunded. -/
theorem closes_once {I : Imm} {t : Nat} {c : Addr} {b b' : Book} {k : Call} {id : Nat} {o : Order}
    (ho : b.orders id = some o) (hfin : o.state = .paid ∨ o.state = .refunded)
    (h : step I t c b k = some b') : b'.orders id = some o := by
  have keep : ∀ {j : Nat} (X : Order), j ≠ id → setO b.orders j X id = some o := by
    intro j X hj; unfold setO; rw [if_neg (Ne.symm hj)]; exact ho
  have ne : ∀ {j : Nat} {o' : Order}, b.orders j = some o' →
      ¬ (o'.state = .paid ∨ o'.state = .refunded) → j ≠ id := by
    intro j o' hj hs hji; subst hji; rw [ho] at hj; cases hj; exact hs hfin
  have fresh : ∀ {j : Nat}, (b.orders j).isNone = true → j ≠ id := by
    intro j hj hji; subst hji; rw [ho] at hj; cases hj
  cases k with
  | buy j price payout =>
    obtain ⟨hn, h⟩ := ite_ok h; obtain ⟨L, -, rfl⟩ := map_ok h; exact keep _ (fresh hn)
  | buyEscrowed j price payout =>
    obtain ⟨hn, h⟩ := ite_ok h; obtain ⟨L, -, rfl⟩ := map_ok h; exact keep _ (fresh hn)
  | confirm j =>
    obtain ⟨o', ho', h⟩ := match_ok h; obtain ⟨hc, h⟩ := ite_ok h
    obtain ⟨L, -, rfl⟩ := map_ok h; exact keep _ (ne ho' (by rw [hc.2]; simp))
  | collect j =>
    obtain ⟨o', ho', h⟩ := match_ok h; obtain ⟨hc, h⟩ := ite_ok h
    obtain ⟨L, -, rfl⟩ := map_ok h; exact keep _ (ne ho' (by rw [hc.1]; simp))
  | contest j =>
    obtain ⟨o', ho', h⟩ := match_ok h; obtain ⟨hc, h⟩ := ite_ok h
    obtain ⟨L, -, rfl⟩ := map_ok h; exact keep _ (ne ho' (by rw [hc.2.1]; simp))
  | verdict j failed holds ws =>
    obtain ⟨o', ho', h⟩ := match_ok h; obtain ⟨hc, h⟩ := ite_ok h
    have hj := ne ho' (by rw [hc.2]; simp)
    cases failed with
    | true =>
      simp only [if_true] at h
      obtain ⟨L, -, rfl⟩ := map_ok h; exact keep _ hj
    | false =>
      simp only [Bool.false_eq_true, if_false] at h
      obtain ⟨L, -, rfl⟩ := map_ok h; exact keep _ hj
  | withdraw =>
    simp only [step] at h
    obtain ⟨L, -, rfl⟩ := map_ok h; exact ho

#print axioms orders_solvent
#print axioms orders_held
#print axioms refund_whole
#print axioms closes_once

end Formal.Nox.Orders
