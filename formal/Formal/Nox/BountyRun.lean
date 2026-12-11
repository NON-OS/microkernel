/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The guarantees of the proof bounty (`Formal.Nox.Bounty`) over every reachable
state: the balance sheet (P14), held funds exactly the open bounties (P15),
the credit cover, a bounty closing once, nothing revealed returning
everything to the poster (P8), and a default paying only the claimants, the
jurors and the treasury (P22, P24).
-/

import Formal.Nox.BountyInv

namespace Formal.Nox.Bounty

open Formal.Nox

theorem open_amt {b : Bounty} (h : b.state ≠ .closed) : openAmt (some b) = b.reward + b.fee := by
  simp [openAmt, h]

/-- **Every call keeps the invariant.** -/
theorem step_inv {P : Params} {t : Nat} {c : Addr} {s s' : S} {k : Call} (I : Inv s)
    (h : step P t c s k = some s') : Inv s' := by
  cases k with
  | post id reward commitEnd revealEnd sealedTests =>
    obtain ⟨hnd, hmem, hh, hbal, hcov⟩ := I
    simp only [step] at h
    split at h
    · rename_i hc
      cases h
      have hnot : id ∉ s.ids := fun m => by
        have := (hmem id).2 m; rw [Option.isNone_iff_eq_none.mp hc.1] at this; cases this
      refine ⟨List.nodup_cons.2 ⟨hnot, hnd⟩, fun j => ?_, ?_, ?_, hcov⟩
      · show (setB s.bounties id _ j).isSome = true ↔ j ∈ id :: s.ids
        rw [setB_isSome, List.mem_cons]; split
        · rename_i hj; simp [hj]
        · rename_i hj; simp [hj, hmem j]
      · show s.m.held + (reward + P.juryFee) =
            ((id :: s.ids).map (fun i => openAmt (setB s.bounties id _ i))).sum
        simp only [List.map_cons, List.sum_cons]
        have : s.ids.map (fun i => openAmt (setB s.bounties id
              ⟨c, reward, P.juryFee, commitEnd, revealEnd, .open_, [], sealedTests, false⟩ i)) =
            s.ids.map (fun i => openAmt (s.bounties i)) :=
          List.map_congr_left fun x hx => by simp [setB, show x ≠ id from fun e => hnot (e ▸ hx)]
        rw [this, hh]; simp [setB, openAmt, heldBy]; omega
      · show s.m.balance + (reward + P.juryFee) = s.m.totalCredit + (s.m.held + (reward + P.juryFee))
        omega
    · cases h
  | commit id machine =>
    simp only [step] at h
    split at h
    · rename_i b hb
      obtain ⟨hc, rfl⟩ := ite_ok h
      exact upd_inv I hb (by rw [open_amt (by rw [hc.1]; simp), open_amt (by rw [hc.1]; simp)])
    · cases h
  | reveal id machine opens =>
    simp only [step] at h
    split at h
    · rename_i b hb
      obtain ⟨hc, rfl⟩ := ite_ok h
      exact upd_inv I hb (by rw [open_amt (by rw [hc.1]; simp), open_amt (by rw [hc.1]; simp)])
    · cases h
  | judge id =>
    simp only [step] at h
    split at h
    · rename_i b hb
      split at h
      · rename_i hc
        split at h
        · cases h
          exact upd_inv I hb (by rw [open_amt (by simp), open_amt (by rw [hc.1]; simp)])
        · cases h
          exact close_inv I hb (by rw [hc.1]; simp) (by simp [amt])
      · cases h
    · cases h
  | sealPanel id =>
    simp only [step] at h
    split at h
    · rename_i b hb
      obtain ⟨hc, rfl⟩ := ite_ok h
      exact upd_inv I hb (by rw [open_amt (by rw [hc.2.2.1]; simp),
        open_amt (by rw [hc.2.2.1]; simp)])
    · cases h
  | verdict id failed bit winners =>
    simp only [step] at h
    split at h
    · rename_i b hb
      obtain ⟨hc, rfl⟩ := ite_ok h
      exact close_inv I hb (by rw [hc.2]; simp) (payout_whole P b failed bit winners)
    · cases h
  | withdraw =>
    obtain ⟨hnd, hmem, hh, hbal, hcov⟩ := I
    simp only [step] at h
    split at h
    · cases h
      have one := hcov [c] (List.nodup_cons.2 ⟨List.not_mem_nil c, List.nodup_nil⟩)
      simp only [sumOn] at one
      refine ⟨hnd, hmem, hh, ?_, ?_⟩
      · show s.m.balance - s.m.credit c = (s.m.totalCredit - s.m.credit c) + s.m.held
        omega
      · intro L hL
        obtain ⟨L', hL', e⟩ := sumOn_clear_le s.m.credit c L hL
        have := hcov L' hL'
        show sumOn (clear s.m.credit c) L ≤ s.m.totalCredit - s.m.credit c
        omega
    · cases h

theorem reach_inv {P : Params} {t : Nat} {s : S} (h : Reach P t s) : Inv s := by
  induction h with
  | init =>
    refine ⟨List.nodup_nil, fun _ => by simp [S.empty], rfl, rfl, fun L _ => ?_⟩
    show sumOn (fun _ => 0) L ≤ 0
    induction L <;> simp_all [sumOn]
  | step _ _ _ _ hk ih => exact step_inv ih hk

/-- **P14**: the balance is the total credit plus what is held. -/
theorem bounty_balance {P : Params} {t : Nat} {s : S} (h : Reach P t s) :
    s.m.balance = s.m.totalCredit + s.m.held := (reach_inv h).2.2.2.1

/-- **P15**: what is held is the reward and fee of every bounty not closed. -/
theorem bounty_held {P : Params} {t : Nat} {s : S} (h : Reach P t s) : s.m.held = heldBy s :=
  (reach_inv h).2.2.1

/-- **Every credit is payable**: the credit of distinct addresses together is
    within the total credit, so a withdrawal never takes the NOX of another. -/
theorem bounty_cover {P : Params} {t : Nat} {s : S} (h : Reach P t s) : Cover s.m :=
  (reach_inv h).2.2.2.2

/-- **A bounty closes once**: a closed bounty is the same after every call. -/
theorem closes_once {P : Params} {t : Nat} {c : Addr} {s s' : S} {k : Call} {id : Nat}
    {b : Bounty} (hb : s.bounties id = some b) (hcl : b.state = .closed)
    (h : step P t c s k = some s') : s'.bounties id = some b := by
  have keep : ∀ {j : Nat} (X : Bounty), j ≠ id → setB s.bounties j X id = some b := by
    intro j X hj; unfold setB; rw [if_neg (Ne.symm hj)]; exact hb
  have ne : ∀ {j : Nat} {b' : Bounty}, s.bounties j = some b' → b'.state ≠ .closed → j ≠ id := by
    intro j b' hj hs hji; subst hji; rw [hb] at hj; cases hj; exact hs hcl
  cases k with
  | post j reward commitEnd revealEnd sealedTests =>
    simp only [step] at h
    split at h
    · rename_i hc; cases h
      exact keep _ fun hji => by subst hji; rw [hb] at hc; cases hc.1
    · cases h
  | withdraw =>
    simp only [step] at h
    split at h
    · cases h; exact hb
    · cases h
  | commit j _ | reveal j _ _ | sealPanel j | verdict j _ _ _ =>
    simp only [step] at h
    split at h
    · rename_i b' hb'
      obtain ⟨hc, rfl⟩ := ite_ok h
      first
        | exact keep _ (ne hb' (by rw [hc.1]; simp))
        | exact keep _ (ne hb' (by rw [hc.2]; simp))
        | exact keep _ (ne hb' (by rw [hc.2.2.1]; simp))
    · cases h
  | judge j =>
    simp only [step] at h
    split at h
    · rename_i b' hb'
      split at h
      · rename_i hc
        split at h <;> cases h <;> exact keep _ (ne hb' (by rw [hc.1]; simp))
      · cases h
    · cases h

/-- **P8**: a judgement with no proof revealed credits the poster the
    reward and the fee, and nothing else. -/
theorem no_proof_refund {P : Params} {t : Nat} {c : Addr} {s s' : S} {id : Nat} {b : Bounty}
    (hb : s.bounties id = some b) (hnone : b.claims.any (·.revealed) = false)
    (h : step P t c s (.judge id) = some s') :
    s'.m = s.m.payAll [(b.poster, b.reward + b.fee)] := by
  simp only [step, hb] at h
  split at h
  · rw [hnone] at h; simp only [Bool.false_eq_true, if_false] at h; cases h; rfl
  · cases h

/-- **P22, P24**: a bounty whose panel was never sealed, or whose seal the
    jury could not open, credits only the revealed claimants, the majority
    jurors and the treasury: never the poster as poster. -/
theorem default_pays_claimants (P : Params) (b : Bounty) (failed : Bool) (bit : Nat → Bool)
    (winners : List Addr) (hdef : (b.sealedTests && !b.panelSealed) = true ∨
      (b.sealedTests && bit SEAL_FAILED_BIT) = true) :
    ∀ p ∈ payout P b failed bit winners,
      p.1 ∈ revealedOwners P b ∨ p.1 ∈ winners ∨ p.1 = P.treasury ∨
        (failed = true ∧ p = (b.poster, b.reward + b.fee) ∧ b.panelSealed = true) := by
  have sh : ∀ (to : List Addr) x, ∀ p ∈ shares to x P.treasury, p.1 ∈ to ∨ p.1 = P.treasury := by
    intro to x p hp
    simp only [shares, List.mem_append, List.mem_map, List.mem_singleton] at hp
    rcases hp with ⟨a, ha, rfl⟩ | rfl
    · exact Or.inl ha
    · exact Or.inr rfl
  intro p hp
  unfold payout at hp; dsimp only at hp
  split at hp
  · rcases List.mem_cons.1 hp with rfl | hp
    · exact Or.inr (Or.inr (Or.inl rfl))
    · rcases sh _ _ p hp with h | h
      · exact Or.inl h
      · exact Or.inr (Or.inr (Or.inl h))
  · rename_i hnf
    split at hp
    · rename_i hf
      simp only [List.mem_singleton] at hp
      refine Or.inr (Or.inr (Or.inr ⟨hf, hp, ?_⟩))
      cases hs : b.sealedTests <;> cases hp' : b.panelSealed <;> simp_all
    · rw [if_pos (by rcases hdef with h | h <;> simp [h])] at hp
      rcases List.mem_append.1 hp with hp | hp
      · rcases sh _ _ p hp with h | h
        · exact Or.inr (Or.inl h)
        · exact Or.inr (Or.inr (Or.inl h))
      · rcases sh _ _ p hp with h | h
        · exact Or.inl h
        · exact Or.inr (Or.inr (Or.inl h))

#print axioms bounty_balance
#print axioms bounty_held
#print axioms bounty_cover
#print axioms closes_once
#print axioms no_proof_refund
#print axioms default_pays_claimants
#print axioms payout_whole

end Formal.Nox.Bounty
