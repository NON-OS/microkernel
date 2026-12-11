/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The capability core `step` refines `Formal.Cap.Step`** (`step_refines`),
on the extracted code of `src/capabilities/core/step.rs`: for every call,
when `step` answers `Ok`, the specification takes a step to a state with the
processes and clock of the abstract state after; on any error nothing
changed. The hypotheses are the naming ones of Copy and Mint and the state
facts the calls need: a well-formed index (`IdxOk`), parents and valid
handles addressable (`ParAddr`, `LinksCover`), and tables whose slots twice
over fit in a `usize`.
-/

import NonosExtraction.CapCoreMoveRefinement
import NonosExtraction.CapCoreRevokeRefinesRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- Revoke on every outcome over a well-formed index: `Ok` is the
    specification step, and an error changes nothing. -/
theorem revoke_refines_all (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c h : Std.U32) (O : IdxOk t)
    (hsz : 2 * total t + 2 ≤ Usize.max) (hacts : Formal.Cap.Acts (abs kd base t clock) c.val) :
    capabilities.core.revoke.revoke t clock c h ⦃ r =>
      (r.1 = .Ok () → Formal.Cap.StepAs P (abs kd base t clock)
        (Formal.Cap.cancelled (abs kd base t clock) (abs kd base r.2.1 r.2.2)) (.revoke c.val h.val)) ∧
      (r.1 ≠ .Ok () → r.2 = (t, clock)) ⦄ := by
  by_cases hok : okB t c h = true
  · by_cases hc : cell t ⟨c, h⟩ = none
    · unfold capabilities.core.revoke.revoke
      simp [handle_ok_spec, hok, get_spec, hc, core.option.Option.is_none]
    · by_cases hclk : clock.val < U64.max
      · apply WP.spec_mono (revoke_step P kd base t clock c h O hc hclk hsz hacts)
        rintro r ⟨hr, -, hst⟩
        exact ⟨fun _ => hst, fun e => absurd hr e⟩
      · have hnone : U64.checked_add clock 1#u64 = none := by
          have := U64.checked_add_bv_spec clock 1#u64
          revert this
          cases U64.checked_add clock 1#u64 with
          | none => intro _; rfl
          | some n => intro h2; exfalso; simp at h2; omega
        unfold capabilities.core.revoke.revoke
        simp [handle_ok_spec, hok, get_spec, lift, hnone, hc]
  · unfold capabilities.core.revoke.revoke
    simp [handle_ok_spec, hok]

/-- **Every call of the capability core refines the specification.** -/
theorem step_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c : Std.U32)
    (call : capabilities.core.types.Call)
    (hslots : P.slots = 4096) (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hcls : ClassesNamed P kd t) (hkd : KindsNamed kd)
    (O : IdxOk t) (hpa : ParAddr t) (hlc : LinksCover t) (hsz : 2 * total t + 2 ≤ Usize.max)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val) :
    capabilities.core.step.step t clock c call ⦃ r =>
      (r.1 = .Ok () → ∃ s', Formal.Cap.Step P (abs kd base t clock) s' ∧
        s'.procs = (abs kd base r.2.1 r.2.2).procs ∧ s'.clock = r.2.2.val) ∧
      (r.1 ≠ .Ok () → r.2 = (t, clock)) ⦄ := by
  have fin : ∀ (x : Result ((core.result.Result Unit capabilities.core.types.CapError) ×
      Tables × Std.U64)) (s' : Tables → Std.U64 → Formal.Cap.St) (a : Formal.Cap.Act),
      (∀ u c', (s' u c').procs = (abs kd base u c').procs ∧ (s' u c').clock = c'.val) →
      x ⦃ r => (r.1 = .Ok () → Formal.Cap.StepAs P (abs kd base t clock) (s' r.2.1 r.2.2) a) ∧
        (r.1 ≠ .Ok () → r.2 = (t, clock)) ⦄ →
      x ⦃ r => (r.1 = .Ok () → ∃ s', Formal.Cap.Step P (abs kd base t clock) s' ∧
        s'.procs = (abs kd base r.2.1 r.2.2).procs ∧ s'.clock = r.2.2.val) ∧
        (r.1 ≠ .Ok () → r.2 = (t, clock)) ⦄ := by
    intro x s' a hs hx
    apply WP.spec_mono hx
    rintro r ⟨h1, h2⟩
    exact ⟨fun e => ⟨_, (h1 e).step, (hs _ _).1, (hs _ _).2⟩, h2⟩
  have hc : ∀ u c', (Formal.Cap.cancelled (abs kd base t clock) (abs kd base u c')).procs =
      (abs kd base u c').procs ∧
      (Formal.Cap.cancelled (abs kd base t clock) (abs kd base u c')).clock = c'.val :=
    fun _ _ => ⟨rfl, rfl⟩
  have ha : ∀ u c', (abs kd base u c').procs = (abs kd base u c').procs ∧
      (abs kd base u c').clock = c'.val := fun _ _ => ⟨rfl, rfl⟩
  match call with
  | .Copy hs hd rights =>
    unfold capabilities.core.step.step; rw [live_spec]; simp only [bind_tc_ok]
    split
    · exact fin _ _ _ ha (copy_refines P kd base t clock c hs hd rights hslots hrow hcls hacts)
    · simp
  | .Mint hs hd rights b =>
    unfold capabilities.core.step.step; rw [live_spec]; simp only [bind_tc_ok]
    split
    · exact fin _ _ _ ha (mint_refines P kd base t clock c hs hd rights b hslots hrow hcls hkd hacts)
    · simp
  | .Move hs hd =>
    unfold capabilities.core.step.step; rw [live_spec]; simp only [bind_tc_ok]
    split
    · exact fin _ _ _ hc (move_refines P kd base t clock c hs hd hslots hrow hcls O hlc hsz hacts)
    · simp
  | .Delete h =>
    unfold capabilities.core.step.step; rw [live_spec]; simp only [bind_tc_ok]
    split
    · exact fin _ _ _ hc (delete_refines P kd base t clock c h O hpa hsz hacts)
    · simp
  | .Revoke h =>
    unfold capabilities.core.step.step; rw [live_spec]; simp only [bind_tc_ok]
    split
    · exact fin _ _ _ hc (revoke_refines_all P kd base t clock c h O hsz hacts)
    · simp

#print axioms step_refines

end NonosExtraction.CapCoreView
