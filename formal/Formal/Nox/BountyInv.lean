/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The proof bounty invariant (`Formal.Nox.Bounty`) and the payouts it rests
on: every payout list credits exactly the reward and the fee, and crediting
out of what is held keeps the balance sheet and the credit cover.
-/

import Formal.Nox.Bounty
import Formal.Nox.EscrowInv

namespace Formal.Nox.Bounty

open Formal.Nox

theorem ite_ok {α : Type} {p : Prop} [Decidable p] {x y : α}
    (h : (if p then some x else none) = some y) : p ∧ x = y := by
  by_cases hp : p
  · rw [if_pos hp] at h; exact ⟨hp, Option.some.inj h⟩
  · rw [if_neg hp] at h; cases h

/-- What a bounty still holds: its reward and fee until it closes. -/
def openAmt : Option Bounty → Nat
  | some b => if b.state = .closed then 0 else b.reward + b.fee
  | none => 0

def heldBy (s : S) : Nat := (s.ids.map (fun id => openAmt (s.bounties id))).sum

/-- Any set of distinct addresses holds at most the total credit. -/
def Cover (m : Money) : Prop := ∀ L : List Addr, L.Nodup → sumOn m.credit L ≤ m.totalCredit

def Inv (s : S) : Prop :=
  s.ids.Nodup ∧ (∀ id, (s.bounties id).isSome = true ↔ id ∈ s.ids) ∧ s.m.held = heldBy s ∧
    s.m.balance = s.m.totalCredit + s.m.held ∧ Cover s.m

def amt (ps : List (Addr × Nat)) : Nat := (ps.map Prod.snd).sum

theorem amt_cons (a : Addr) (v : Nat) (ps : List (Addr × Nat)) : amt ((a, v) :: ps) = v + amt ps := by
  simp [amt]

theorem payAll_money (m : Money) (ps : List (Addr × Nat)) (h : amt ps ≤ m.held) :
    (m.payAll ps).held = m.held - amt ps ∧ (m.payAll ps).totalCredit = m.totalCredit + amt ps ∧
      (m.payAll ps).balance = m.balance := by
  induction ps generalizing m with
  | nil => simp [Money.payAll, amt]
  | cons p ps ih =>
    obtain ⟨a, v⟩ := p
    rw [amt_cons] at h ⊢
    have hp : (m.pay a v).held = m.held - v := rfl
    have ht : (m.pay a v).totalCredit = m.totalCredit + v := rfl
    have hb : (m.pay a v).balance = m.balance := rfl
    obtain ⟨h1, h2, h3⟩ := ih (m.pay a v) (by rw [hp]; omega)
    have e : m.payAll ((a, v) :: ps) = (m.pay a v).payAll ps := rfl
    rw [e, h1, h2, h3, hp, ht, hb]
    exact ⟨by omega, by omega, rfl⟩

theorem payAll_cover (m : Money) (ps : List (Addr × Nat)) (h : Cover m) : Cover (m.payAll ps) := by
  induction ps generalizing m with
  | nil => exact h
  | cons p ps ih =>
    obtain ⟨a, v⟩ := p
    apply ih
    intro L hL
    have := sumOn_bump m.credit a v L hL
    have := h L hL
    simp only [Money.pay]; omega

theorem amt_append (p q : List (Addr × Nat)) : amt (p ++ q) = amt p + amt q := by
  induction p with
  | nil => simp [amt]
  | cons x p ih => obtain ⟨a, v⟩ := x; rw [List.cons_append, amt_cons, amt_cons, ih]; omega

theorem amt_const (to : List Addr) (e : Nat) : amt (to.map fun a => (a, e)) = to.length * e := by
  induction to with
  | nil => simp [amt]
  | cons a l ih => simp only [amt, List.map_map] at ih ⊢; simp [ih, Nat.succ_mul]; omega

/-- **Shares lose and make nothing.** -/
theorem shares_amt (to : List Addr) (x : Nat) (r : Addr) : amt (shares to x r) = x := by
  unfold shares; rw [amt_append, amt_const]
  simp only [amt, List.map_cons, List.map_nil, List.sum_cons, List.sum_nil, evenSplit]
  split
  · simp
  · dsimp only
    have h1 := Nat.div_mul_le_self x to.length
    have h2 : to.length * (x / to.length) = x / to.length * to.length := Nat.mul_comm _ _
    omega

/-- **A closing credits exactly the reward and the fee**, every branch. -/
theorem payout_whole (P : Params) (b : Bounty) (failed : Bool) (bit : Nat → Bool)
    (winners : List Addr) : amt (payout P b failed bit winners) = b.reward + b.fee := by
  unfold payout
  dsimp only
  split
  · rw [amt_cons, shares_amt]; omega
  · split
    · simp [amt]
    · rw [amt_append, shares_amt]
      split
      · rw [shares_amt]; omega
      · split <;> (simp [amt]; try omega)

theorem setB_isSome (f : Nat → Option Bounty) (id : Nat) (b : Bounty) (j : Nat) :
    (setB f id b j).isSome = (if j = id then true else (f j).isSome) := by
  unfold setB; split <;> rfl

theorem openAmt_le (s : S) (hnd : s.ids.Nodup) (id : Nat) (hid : id ∈ s.ids) :
    openAmt (s.bounties id) ≤ heldBy s := by
  unfold heldBy
  have := Formal.Nox.Escrow.sum_set s.ids hnd (fun i => openAmt (s.bounties i))
    (fun i => if i = id then 0 else openAmt (s.bounties i)) id hid (fun p hp => by simp [hp])
  simp only [if_true] at this
  omega

/-- Replacing a bounty: the held sum moves by the difference of the two. -/
theorem heldBy_set (s : S) (hnd : s.ids.Nodup) (id : Nat) (hid : id ∈ s.ids) (b' : Bounty) :
    (s.ids.map (fun i => openAmt (setB s.bounties id b' i))).sum + openAmt (s.bounties id) =
      heldBy s + openAmt (some b') := by
  have := Formal.Nox.Escrow.sum_set s.ids hnd (fun i => openAmt (s.bounties i))
    (fun i => openAmt (setB s.bounties id b' i)) id hid (fun p hp => by simp [setB, hp])
  have hg : setB s.bounties id b' id = some b' := by simp [setB]
  simp only [] at this
  rw [hg] at this
  unfold heldBy; omega

theorem mem_iff_set (s : S) (I : ∀ id, (s.bounties id).isSome = true ↔ id ∈ s.ids) (id : Nat)
    (hid : id ∈ s.ids) (b' : Bounty) (j : Nat) :
    (setB s.bounties id b' j).isSome = true ↔ j ∈ s.ids := by
  rw [setB_isSome]; split
  · rename_i hj; subst hj; simp [hid]
  · exact I j

/-- A bounty replaced by one holding the same, the money untouched. -/
theorem upd_inv {s : S} {id : Nat} {b b' : Bounty} (I : Inv s) (hb : s.bounties id = some b)
    (he : openAmt (some b') = openAmt (some b)) :
    Inv { s with bounties := setB s.bounties id b' } := by
  obtain ⟨hnd, hmem, hh, hbal, hcov⟩ := I
  have hid : id ∈ s.ids := (hmem id).1 (by rw [hb]; rfl)
  refine ⟨hnd, mem_iff_set s hmem id hid b', ?_, hbal, hcov⟩
  have := heldBy_set s hnd id hid b'
  rw [hb, he] at this
  show s.m.held = (s.ids.map (fun i => openAmt (setB s.bounties id b' i))).sum
  omega

/-- An open bounty closed, its reward and fee credited out. -/
theorem close_inv {s : S} {id : Nat} {b : Bounty} {ps : List (Addr × Nat)} (I : Inv s)
    (hb : s.bounties id = some b) (hst : b.state ≠ .closed) (hps : amt ps = b.reward + b.fee) :
    Inv (closeWith s id b ps) := by
  obtain ⟨hnd, hmem, hh, hbal, hcov⟩ := I
  have hid : id ∈ s.ids := (hmem id).1 (by rw [hb]; rfl)
  have hle := openAmt_le s hnd id hid
  rw [hb] at hle; simp only [openAmt, if_neg hst] at hle
  have mo := payAll_money s.m ps (by omega)
  refine ⟨hnd, mem_iff_set s hmem id hid _, ?_, ?_, payAll_cover s.m ps hcov⟩
  · have := heldBy_set s hnd id hid { b with state := .closed }
    have hc : openAmt (some { b with state := .closed }) = 0 := by simp [openAmt]
    have ho : openAmt (some b) = b.reward + b.fee := by simp [openAmt, hst]
    rw [hb, hc, ho] at this
    show (s.m.payAll ps).held = (s.ids.map (fun i => openAmt (setB s.bounties id _ i))).sum
    omega
  · show (s.m.payAll ps).balance = (s.m.payAll ps).totalCredit + (s.m.payAll ps).held
    omega

end Formal.Nox.Bounty
