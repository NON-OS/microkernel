/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`revoke::derived`, on the extracted code of `src/capabilities/core/revoke.rs`:
when it answers yes, the capability at `x` is derived from the one at `a`
through the parent fields (`DescV`). Revoke clears a slot only after this
check, so it never clears one outside `a` derivations, whatever the index
holds.
-/

import NonosExtraction.CapCoreLinkOpsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The parent named by the capability at `x`. -/
def parV (t : Tables) (x : SlotRef) : Option SlotRef := (cell t x).bind (·.parent)

/-- `y` is derived from `a`: a chain of parent fields leads from `y` to `a`. -/
inductive DescV (t : Tables) : SlotRef → SlotRef → Prop
  | child {y a} : parV t y = some a → DescV t y a
  | up {y z a} : DescV t y z → parV t z = some a → DescV t y a

theorem parent_spec (t : Tables) (x : SlotRef) :
    capabilities.core.revoke.parent t x = ok (parV t x) := by
  unfold capabilities.core.revoke.parent parV
  rw [get_spec]; simp only [bind_tc_ok]
  cases cell t x <;> rfl

theorem slotref_eq (y a : SlotRef) :
    capabilities.core.types.SlotRef.Insts.CoreCmpPartialEqSlotRef.eq y a = ok (decide (y = a)) := by
  unfold capabilities.core.types.SlotRef.Insts.CoreCmpPartialEqSlotRef.eq
  rcases y with ⟨yp, yh⟩; rcases a with ⟨ap, ah⟩
  split <;> simp_all

theorem derived_loop_spec (t : Tables) (x a at1 : SlotRef) (left : Std.Usize) (found stop : Bool)
    (hf : found = true → DescV t x a) (ha : at1 = x ∨ DescV t x at1) :
    capabilities.core.revoke.derived_loop t a at1 left found stop ⦃ r => r = true → DescV t x a ⦄ := by
  unfold capabilities.core.revoke.derived_loop
  apply loop.spec_decr_nat
    (measure := fun (st : SlotRef × Std.Usize × Bool × Bool) => st.2.1.val)
    (inv := fun (st : SlotRef × Std.Usize × Bool × Bool) =>
      (st.2.2.1 = true → DescV t x a) ∧ (st.1 = x ∨ DescV t x st.1))
  · rintro ⟨c, l, f, s⟩ ⟨hf, hc⟩
    simp only at hf hc
    dsimp only
    unfold capabilities.core.revoke.derived_loop.body
    split
    · simpa using hf
    · split
      · simp only [parent_spec, bind_tc_ok]
        cases hp : parV t c with
        | none =>
          simp only [bind_tc_ok]
          step*
        | some y =>
          simp only [slotref_eq, bind_tc_ok]
          by_cases hy : y = a
          · subst hy
            simp only [decide_true, if_true, bind_tc_ok]
            step*
            refine ⟨fun _ => ?_, hc, by scalar_tac⟩
            rcases hc with rfl | hc
            · exact DescV.child hp
            · exact DescV.up hc hp
          · simp only [hy, decide_false, Bool.false_eq_true, if_false, bind_tc_ok]
            step*
            refine ⟨hf, Or.inr ?_, by scalar_tac⟩
            rcases hc with rfl | hc
            · exact DescV.child hp
            · exact DescV.up hc hp
      · simpa using hf
  · exact ⟨hf, ha⟩

/-- **A yes from `derived` is a derivation.** -/
theorem derived_spec (t : Tables) (x a : SlotRef) (bound : Std.Usize) :
    capabilities.core.revoke.derived t x a bound ⦃ r => r = true → DescV t x a ⦄ := by
  unfold capabilities.core.revoke.derived
  exact derived_loop_spec t x a x bound false false (by simp) (Or.inl rfl)

end NonosExtraction.CapCoreView
