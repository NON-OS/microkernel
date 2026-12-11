/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

No privileged function. `Params` is fixed at deployment and `step` returns
no new one, so no call changes a parameter. Beyond that: no call outcome
depends on who makes it, except a withdrawal, which reaches only the
the credit of caller. The team address therefore has no call that any
other address lacks, and its credit only grows unless it withdraws. Every
settlement pays the team exactly its part of the fee.
-/

import Formal.Nox.Solvency

namespace Formal.Nox

/-- Every call but a withdrawal has the same outcome whoever makes it. -/
theorem caller_irrelevant (P : Params) (t : Nat) (s : Ledger) (a b : Addr)
    (k : Call) (hk : k ≠ .withdraw) : step P t a s k = step P t b s k := by
  cases k with
  | payPot w _ _ => cases w <;> rfl
  | withdraw => exact absurd rfl hk
  | _ => rfl

/-- What the address of the team can do, any address can do with the same
outcome. -/
theorem team_no_power (P : Params) (t : Nat) (s : Ledger) (x : Addr) (k : Call)
    (hk : k ≠ .withdraw) : step P t P.team s k = step P t x s k :=
  caller_irrelevant P t s P.team x k hk

/-- A withdrawal clears the credit of the caller, pays out exactly that credit
and touches the credit of no other address. -/
theorem withdraw_own (P : Params) (t : Nat) (c : Addr) (s s' : Ledger)
    (h : step P t c s .withdraw = some s') :
    s'.credit c = 0 ∧ (∀ x, x ≠ c → s'.credit x = s.credit x) ∧
      s'.balance = s.balance - s.credit c ∧ s'.held = s.held := by
  simp only [step, Option.some.injEq] at h; subst h
  refine ⟨by simp [clear], fun x hx => by simp [clear, hx], rfl, rfl⟩

/-- The team address only receives: its credit never falls, except when
the team itself withdraws. -/
theorem team_only_receives (P : Params) (t : Nat) (c : Addr) (s s' : Ledger)
    (k : Call) (h : step P t c s k = some s') (hk : c ≠ P.team ∨ k ≠ .withdraw) :
    s.credit P.team ≤ s'.credit P.team := by
  cases k with
  | hold a => simp only [step] at h; split at h <;> simp at h; subst h; exact Nat.le_refl _
  | settle a p =>
    simp only [step] at h; split at h <;> simp at h; subst h
    simp only [bump]; split <;> split <;> omega
  | refund a p =>
    simp only [step] at h; split at h <;> simp at h; subst h
    simp only [bump]; split <;> omega
  | payPot w a p =>
    cases w <;> simp only [step] at h <;> split at h <;> simp at h <;> subst h <;>
      exact Nat.le_refl _
  | withdraw =>
    have hc : c ≠ P.team := hk.resolve_right (fun e => e rfl)
    simp only [step, Option.some.injEq] at h; subst h
    simp [clear, Ne.symm hc]

/-- A settlement of `a` to a payee other than the team: the payee is
credited the payment less the fee, the team exactly its 30%, the pools
exactly their 50% and 20%, and nothing else moves. -/
theorem settle_pays (P : Params) (t : Nat) (c payee : Addr) (a : Nat)
    (s s' : Ledger) (hp : payee ≠ P.team)
    (h : step P t c s (.settle a payee) = some s') :
    s'.credit payee = s.credit payee + (a - feeOf a) ∧
      s'.credit P.team = s.credit P.team + (split a).team ∧
      s'.workPot = s.workPot + (split a).work ∧
      s'.creatorPot = s.creatorPot + (split a).creators ∧
      s'.held = s.held - a ∧ s'.balance = s.balance ∧
      (∀ x, x ≠ payee → x ≠ P.team → s'.credit x = s.credit x) := by
  simp only [step] at h; split at h <;> simp at h; subst h
  refine ⟨?_, ?_, rfl, rfl, rfl, rfl, ?_⟩
  · simp [bump, hp]; rfl
  · simp [bump, Ne.symm hp]
  · intro x h1 h2; simp [bump, h1, h2]

end Formal.Nox
