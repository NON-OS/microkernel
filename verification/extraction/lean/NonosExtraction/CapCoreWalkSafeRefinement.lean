/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The walk of Revoke, on the extracted code of `src/capabilities/core/revoke.rs`,
whatever the derivation index holds: it never fails, and each capability it
leaves either as it was or empty, and empty only if it was derived from `a`
in the tables the walk began with (`walk_safe`). So a revoke that ends in
`IndexBroken` has cleared a subset of `a` derivations and nothing outside
them.
-/

import NonosExtraction.CapCorePutRefinement
import NonosExtraction.CapCoreDerivedRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- `u` is `t` with some of `a` derivations emptied, and nothing else changed. -/
def Cleared (t u : Tables) (a : SlotRef) : Prop :=
  ∀ y, cell u y = cell t y ∨ (cell u y = none ∧ DescV t y a)

theorem cleared_refl (t : Tables) (a : SlotRef) : Cleared t t a := fun _ => Or.inl rfl

/-- Emptying slots only removes derivations. -/
theorem descV_of_cleared {t u : Tables} {a : SlotRef} (h : Cleared t u a) {y b : SlotRef}
    (hd : DescV u y b) : DescV t y b := by
  have hp : ∀ z c, parV u z = some c → parV t z = some c := by
    intro z c hz
    rcases h z with he | ⟨hn, -⟩
    · unfold parV at hz ⊢; rw [← he]; exact hz
    · unfold parV at hz; rw [hn] at hz; cases hz
  induction hd with
  | child hz => exact DescV.child (hp _ _ hz)
  | up _ hz ih => exact DescV.up ih (hp _ _ hz)

/-- Emptying one more of `a` derivations keeps the promise of the walk. -/
theorem cleared_put {t u : Tables} {a x : SlotRef} (h : Cleared t u a) (hx : DescV u x a) :
    Cleared t (putV u x none) a := by
  intro y
  rw [cell_putV]
  split
  · rename_i hy
    obtain ⟨-, rfl⟩ := hy
    exact Or.inr ⟨rfl, descV_of_cleared h hx⟩
  · exact h y

theorem slot_count_spec (t : Tables) :
    capabilities.core.revoke.slot_count t ⦃ _ => True ⦄ := by
  unfold capabilities.core.revoke.slot_count capabilities.core.revoke.slot_count_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Std.Usize × Std.Usize) => t.length - st.2.val)
    (inv := fun (st : Std.Usize × Std.Usize) => st.2.val ≤ t.length)
  · rintro ⟨n, i⟩ hi
    simp only at hi
    dsimp only
    unfold capabilities.core.revoke.slot_count_loop.body
    simp only [lift, bind_tc_ok]
    step*
  · simp

theorem walk_loop_spec (t0 t : Tables) (a : SlotRef) (slots fuel : Std.Usize) (cur : SlotRef)
    (ok1 done1 : Bool) (h : Cleared t0 t a) :
    capabilities.core.revoke.walk_loop t a slots fuel cur ok1 done1 ⦃ r => Cleared t0 r.2 a ⦄ := by
  unfold capabilities.core.revoke.walk_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Tables × Std.Usize × SlotRef × Bool × Bool) =>
      st.2.1.val + (if st.2.2.2.2 then 0 else 1))
    (inv := fun (st : Tables × Std.Usize × SlotRef × Bool × Bool) => Cleared t0 st.1 a)
  · rintro ⟨u, f, c, o, d⟩ hu
    simp only at hu
    dsimp only
    unfold capabilities.core.revoke.walk_loop.body
    split
    · simpa using hu
    · split
      · simp_all
      · simp only [at_spec, bind_tc_ok]
        step
        split
        · simp only [slotref_eq, bind_tc_ok]
          split
          · simp_all
          · step with derived_spec
            split
            · simp only [parent_spec, bind_tc_ok]
              split
              · simp_all
              · simp only [put_spec]
                refine ⟨cleared_put hu (by simp_all), by simp; scalar_tac⟩
            · simp_all
        · simp_all
  · exact h

/-- **The walk clears only `a` derivations,** whatever the index holds, and
    it never fails. -/
theorem walk_safe (t : Tables) (a : SlotRef) :
    capabilities.core.revoke.walk t a ⦃ r => Cleared t r.2 a ⦄ := by
  unfold capabilities.core.revoke.walk
  step with slot_count_spec
  simp only [lift, bind_tc_ok]
  step
  exact walk_loop_spec t t a _ _ a true false (cleared_refl t a)

end NonosExtraction.CapCoreView
