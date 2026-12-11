/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Revoke keeps the core state invariant (`revoke_inv`), on the extracted code
of `src/capabilities/core/revoke.rs`, when its tables' slots twice over fit
in a `usize`: the walk keeps every handle validity and index entry
(`walk_cover`), and a parent outside the revoked subtree is never emptied.
-/

import NonosExtraction.CapCoreInvDeriveRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

attribute [local instance] Classical.propDecidable

/-- Every handle keeps its validity and its index entry. -/
def SameCover (t u : Tables) : Prop :=
  (∀ pid h, okB u pid h = okB t pid h) ∧ (∀ y, addrB u y = addrB t y) ∧ SameShape t u

theorem walk_loop_cover (t0 t : Tables) (a : SlotRef) (slots fuel : Std.Usize) (cur : SlotRef)
    (ok1 done1 : Bool) (h : SameCover t0 t) :
    capabilities.core.revoke.walk_loop t a slots fuel cur ok1 done1 ⦃ r => SameCover t0 r.2 ⦄ := by
  unfold capabilities.core.revoke.walk_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Tables × Std.Usize × SlotRef × Bool × Bool) =>
      st.2.1.val + (if st.2.2.2.2 then 0 else 1))
    (inv := fun (st : Tables × Std.Usize × SlotRef × Bool × Bool) => SameCover t0 st.1)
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
                refine ⟨⟨fun p hh => by rw [okB_putV]; exact hu.1 p hh,
                  fun y => by rw [addrB_putV]; exact hu.2.1 y, shape_trans hu.2.2 (shape_putV _ _ _)⟩,
                  by simp; scalar_tac⟩
            · simp_all
        · simp_all
  · exact h

theorem walk_cover (t : Tables) (a : SlotRef) :
    capabilities.core.revoke.walk t a ⦃ r => SameCover t r.2 ⦄ := by
  unfold capabilities.core.revoke.walk
  step with slot_count_spec
  simp only [lift, bind_tc_ok]
  step
  exact walk_loop_cover t t a _ _ a true false ⟨fun _ _ => rfl, fun _ => rfl, shape_refl t⟩

/-- **Revoke keeps the state invariant**, on every outcome. -/
theorem revoke_inv (t : Tables) (clock : Std.U64) (pid h : Std.U32) (I : CoreInv t)
    (hsz : 2 * total t + 2 ≤ Usize.max) :
    capabilities.core.revoke.revoke t clock pid h ⦃ r =>
      CoreInv r.2.1 ∧ SameShape t r.2.1 ∧ CellsFrom t r.2.1 ⦄ := by
  unfold capabilities.core.revoke.revoke
  rw [handle_ok_spec]; simp only [bind_tc_ok]
  split
  · rw [get_spec]; simp only [bind_tc_ok, lift]
    split
    · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩
    · split
      · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩
      · step with spec_and (walk_complete t ⟨pid, h⟩ I.idx hsz) (walk_cover t ⟨pid, h⟩)
        simp only [b2_post1, if_true, WP.spec_ok]
        have hc := b2_post3
        have hcv := b2_post4
        refine ⟨⟨b2_post2, fun y z hy => ?_, fun y hy => ?_⟩, hcv.2.2,
          cellsFrom_sub (fun y k hy => by
            rw [hc] at hy
            split at hy
            · cases hy
            · exact hy)⟩
        · unfold parV at hy
          rw [hc] at hy ⊢
          split at hy
          · cases hy
          · rename_i hny
            have hty : parV t y = some z := by unfold parV; exact hy
            split
            · rename_i hz
              exact absurd (descV_trans (DescV.child hty) hz) hny
            · exact I.held y z hty
        · rw [hcv.2.1]; rw [hcv.1] at hy; exact I.cover y hy
  · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩

end NonosExtraction.CapCoreView
