/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Every call keeps the settlement solvent, and held funds never exceed the cap
of the moment, over every sequence of calls from deployment.
-/

import Formal.Nox.Sum

namespace Formal.Nox

/-- Every call keeps the ledger solvent. -/
theorem step_solvent {P : Params} {t : Nat} {c : Addr} {s s' : Ledger} {k : Call}
    (hs : Solvent s) (h : step P t c s k = some s') : Solvent s' := by
  intro L hL
  have base := hs L hL
  cases k with
  | hold a =>
    simp only [step] at h; split at h <;> simp at h; subst h; simp only; omega
  | settle a payee =>
    simp only [step] at h; split at h <;> simp at h; subst h; simp only
    have b1 := sumOn_bump (bump s.credit payee (a - (split a).fee)) P.team (split a).team L hL
    have b2 := sumOn_bump s.credit payee (a - (split a).fee) L hL
    have sum := split_sum a
    have fb := (fee_bounds a).1
    have pf : (split a).fee = feeOf a := rfl
    omega
  | refund a to =>
    simp only [step] at h; split at h <;> simp at h; subst h; simp only
    have b := sumOn_bump s.credit to a L hL
    omega
  | payPot w a to =>
    cases w <;> simp only [step] at h <;> split at h <;> simp at h <;> subst h <;>
      simp only <;> omega
  | withdraw =>
    simp only [step] at h; simp at h; subst h; simp only
    obtain ⟨L', hL', e⟩ := sumOn_clear_le s.credit c L hL
    have := hs L' hL'
    omega

/-- The ledgers reachable from deployment at time `t`, with time never
running backwards. -/
inductive Reachable (P : Params) : Nat → Ledger → Prop
  | init : Reachable P P.genesis Ledger.empty
  | step {t t' : Nat} {s s' : Ledger} (c : Addr) (k : Call) :
      Reachable P t s → t ≤ t' → Formal.Nox.step P t' c s k = some s' →
      Reachable P t' s'

/-- The cap grows with time and never shrinks. -/
theorem capAt_mono (P : Params) {t₁ t₂ : Nat} (h : t₁ ≤ t₂) :
    capAt P t₁ ≤ capAt P t₂ := by
  unfold capAt
  have hd : (t₁ - P.genesis) / YEAR ≤ (t₂ - P.genesis) / YEAR := by
    unfold YEAR; omega
  have hp := Nat.pow_le_pow_right (by decide : 2 > 0) hd
  have hm := Nat.mul_le_mul_left P.cap0 hp
  exact Nat.le_min.mpr ⟨Nat.min_le_left _ _, Nat.le_trans (Nat.min_le_right _ _) hm⟩

/-- The contract overflow-free form of the cap equals the specification. -/
theorem capAt_eq (P : Params) (t : Nat) :
    capAt P t = let d := (t - P.genesis) / YEAR
      if P.cap0 ≤ P.capMax / 2 ^ d then P.cap0 * 2 ^ d else P.capMax := by
  simp only [capAt]
  have hpos : 0 < 2 ^ ((t - P.genesis) / YEAR) := Nat.pos_pow_of_pos _ (by decide)
  split
  · rename_i h
    have := (Nat.le_div_iff_mul_le hpos).mp h
    exact Nat.min_eq_right this
  · rename_i h
    have : ¬ P.cap0 * 2 ^ ((t - P.genesis) / YEAR) ≤ P.capMax :=
      fun m => h ((Nat.le_div_iff_mul_le hpos).mpr m)
    exact Nat.min_eq_left (by omega)

/-- Every reachable ledger is solvent. -/
theorem reachable_solvent {P : Params} {t : Nat} {s : Ledger}
    (h : Reachable P t s) : Solvent s := by
  induction h with
  | init => intro L _; simp [Ledger.empty]; induction L <;> simp_all [sumOn]
  | step _ _ _ _ hk ih => exact step_solvent ih hk

/-- Held funds never exceed the cap of the moment. -/
theorem reachable_held_le_cap {P : Params} {t : Nat} {s : Ledger}
    (h : Reachable P t s) : s.held ≤ capAt P t := by
  induction h with
  | init => exact Nat.zero_le _
  | @step t t' s s' c k _ htt hk ih =>
    have mono := capAt_mono P htt
    cases k with
    | hold a => simp only [step] at hk; split at hk <;> simp at hk; subst hk; simpa
    | settle a p => simp only [step] at hk; split at hk <;> simp at hk; subst hk; simp; omega
    | refund a p => simp only [step] at hk; split at hk <;> simp at hk; subst hk; simp; omega
    | payPot w a p =>
      cases w <;> simp only [step] at hk <;> split at hk <;> simp at hk <;> subst hk <;>
        simp <;> omega
    | withdraw => simp only [step] at hk; simp at hk; subst hk; simp; omega

end Formal.Nox
