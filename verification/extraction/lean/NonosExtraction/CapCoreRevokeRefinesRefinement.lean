/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Revoke refines the specification** (`revoke_refines`), on the extracted code
of `src/capabilities/core/revoke.rs`. Over a well-formed index, for an
occupied slot, a clock below its limit and tables whose slots twice over fit
in a `usize`, `revoke` answers `Ok`, and the specification `RevokePost`
holds between the abstract states before and after, with the waiters of
every emptied slot woken (`cancelled`, which the kernel `cancel_gone` does
after the step). With a running thread acting on the table of the caller, that is
the specification `Step.revoke` (`revoke_step`).
-/

import NonosExtraction.CapCoreRowsRefinement
import NonosExtraction.CapCoreSlotBoundRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

attribute [local instance] Classical.propDecidable

theorem spec_and {α : Type} {x : Result α} {P Q : α → Prop} (hp : x ⦃ r => P r ⦄)
    (hq : x ⦃ r => Q r ⦄) : x ⦃ r => P r ∧ Q r ⦄ := by
  obtain ⟨r1, h1, p1⟩ := WP.spec_imp_exists hp
  obtain ⟨r2, h2, q2⟩ := WP.spec_imp_exists hq
  rw [h1] at h2 ⊢
  cases h2
  exact ⟨p1, q2⟩

/-- The cells after an exact revoke, read at any specification slot. -/
theorem cellN_revoked {t u : Tables} {a : SlotRef}
    (hc : ∀ y, cell u y = if DescV t y a then none else cell t y) (p h : Nat) :
    cellN u p h = if (∃ y, absSlot y = ⟨p, h⟩ ∧ DescV t y a) then none else cellN t p h := by
  unfold cellN
  split
  · rename_i hp
    split
    · rename_i hh
      rw [hc]
      congr 1
      apply propext
      constructor
      · intro hd; exact ⟨_, absSlot_refOf p h hp hh, hd⟩
      · rintro ⟨y, hy, hd⟩
        rw [← absSlot_refOf p h hp hh] at hy
        rw [← absSlot_inj hy]; exact hd
    · simp
  · simp

theorem revokePost_of (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) {t u : Tables}
    {c c' : Std.U64} {a : SlotRef}
    (hc : ∀ y, cell u y = if DescV t y a then none else cell t y) (hr : SameRows t u)
    (hclk : c'.val = c.val + 1) :
    Formal.Cap.RevokePost (abs kd base t c) (Formal.Cap.cancelled (abs kd base t c) (abs kd base u c'))
      (absSlot a) := by
  have hl : ∀ x : Formal.Cap.Slot, (abs kd base u c').lookup x =
      if (∃ y, absSlot y = x ∧ DescV t y a) then none else (abs kd base t c).lookup x := by
    intro x
    rw [lookup_abs, lookup_abs, cellN_revoked hc]
    split <;> rfl
  have hd : ∀ x, Formal.Cap.Desc (abs kd base t c) x (absSlot a) ↔ ∃ y, absSlot y = x ∧ DescV t y a := by
    intro x
    constructor
    · intro hx
      obtain ⟨y, rfl, hy⟩ := descV_of_desc kd base t c hx a rfl
      exact ⟨y, rfl, hy⟩
    · rintro ⟨y, rfl, hy⟩
      exact (desc_abs_iff kd base t c y a).2 hy
  refine ⟨?_, ?_, ?_, ?_, rfl, rfl, ?_, rfl, rfl, rfl, rfl⟩
  · intro p
    simp only [Formal.Cap.maskOf_cancelled]
    unfold Formal.Cap.St.maskOf abs
    simp only [liveN_rows hr, maskN_rows hr]
    split <;> rfl
  · intro x k hk
    simp only [Formal.Cap.lookup_cancelled] at hk
    rw [hl] at hk
    split at hk
    · cases hk
    · exact hk
  · intro x hx
    simp only [Formal.Cap.lookup_cancelled]
    rw [hl, if_pos ((hd x).1 hx)]
  · intro x hx
    simp only [Formal.Cap.lookup_cancelled]
    rw [hl, if_neg (fun h => hx ((hd x).2 h))]
  · show c'.val = c.val + 1
    exact hclk

theorem revoke_refines (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables)
    (clock : Std.U64) (pid h : Std.U32) (O : IdxOk t) (hc : cell t ⟨pid, h⟩ ≠ none)
    (hclk : clock.val < U64.max) (hsz : 2 * total t + 2 ≤ Usize.max) :
    capabilities.core.revoke.revoke t clock pid h ⦃ r =>
      r.1 = .Ok () ∧ IdxOk r.2.1 ∧
      Formal.Cap.RevokePost (abs kd base t clock)
        (Formal.Cap.cancelled (abs kd base t clock) (abs kd base r.2.1 r.2.2)) ⟨pid.val, h.val⟩ ⦄ := by
  unfold capabilities.core.revoke.revoke
  have hok := okB_of_cell hc
  rw [handle_ok_spec]; simp only [hok, if_true, bind_tc_ok]
  rw [get_spec]
  simp only [bind_tc_ok, lift]
  have hn : ¬ (core.option.Option.is_none (cell t ⟨pid, h⟩) = true) := by
    cases e : cell t ⟨pid, h⟩
    · exact absurd e hc
    · simp [core.option.Option.is_none]
  simp only [hn, if_false, Bool.false_eq_true]
  have hadd : ∃ n : Std.U64, U64.checked_add clock 1#u64 = some n ∧ n.val = clock.val + 1 := by
    have := U64.checked_add_bv_spec clock 1#u64
    revert this
    cases U64.checked_add clock 1#u64 with
    | none => intro h; simp at h; omega
    | some n => intro h; exact ⟨n, rfl, by simpa using h.2.1⟩
  obtain ⟨n, hn1, hn2⟩ := hadd
  rw [hn1]
  simp only
  step with spec_and (walk_complete t ⟨pid, h⟩ O hsz) (walk_rows t ⟨pid, h⟩)
  simp only [b2_post1, if_true, WP.spec_ok]
  exact ⟨trivial, b2_post2, revokePost_of kd base b2_post3 b2_post4 hn2⟩

/-- **Revoke is the specification `Step.revoke`.** -/
theorem revoke_step (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (t : Tables) (clock : Std.U64) (pid h : Std.U32) (O : IdxOk t) (hc : cell t ⟨pid, h⟩ ≠ none)
    (hclk : clock.val < U64.max) (hsz : 2 * total t + 2 ≤ Usize.max)
    (hacts : Formal.Cap.Acts (abs kd base t clock) pid.val) :
    capabilities.core.revoke.revoke t clock pid h ⦃ r =>
      r.1 = .Ok () ∧ IdxOk r.2.1 ∧ Formal.Cap.StepAs P (abs kd base t clock)
        (Formal.Cap.cancelled (abs kd base t clock) (abs kd base r.2.1 r.2.2)) (.revoke pid.val h.val) ⦄ := by
  apply WP.spec_mono (revoke_refines kd base t clock pid h O hc hclk hsz)
  rintro r ⟨hok, Or, hpost⟩
  obtain ⟨k, hk⟩ : ∃ k, cell t ⟨pid, h⟩ = some k := Option.ne_none_iff_exists'.mp hc
  have hl : (abs kd base t clock).lookup ⟨pid.val, h.val⟩ = some (absCap kd k) := by
    have := lookup_abs_slot kd base t clock ⟨pid, h⟩
    rw [hk] at this; exact this
  exact ⟨hok, Or, Formal.Cap.StepAs.revoke _ _ pid.val h.val _ hl hpost hacts⟩

#print axioms revoke_refines
#print axioms revoke_step

end NonosExtraction.CapCoreView
