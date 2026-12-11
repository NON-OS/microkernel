/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Delete keeps the core state invariant (`delete_inv`), on the extracted code
of `src/capabilities/core/relink.rs`, when the tables' slots twice over fit in
a `usize`: the children of the deleted slot are handed to its own parent, which is
held, and only then is the slot emptied.
-/

import NonosExtraction.CapCoreInvRevokeRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem inv_delete_put {t r1 : Tables} (I : CoreInv t) {x : SlotRef} {k : Cap}
    (hk : cell t x = some k) (O1 : IdxOk r1) (hok : ∀ pid h, okB r1 pid h = okB t pid h)
    (har : ∀ y, addrB r1 y = addrB t y)
    (hc : ∀ y, cell r1 y = (cell t y).map (repoint x k.parent)) :
    CoreInv (putV r1 x none) := by
  have hkx : k.parent ≠ some x := fun e =>
    I.idx.acyc x (DescV.child (by unfold parV; rw [hk]; exact e))
  have hc1 : cell r1 x = some k := by rw [hc, hk]; simp [repoint, hkx]
  have hcn : cell r1 x ≠ none := by rw [hc1]; simp
  have hpx : parV r1 x = k.parent := by unfold parV; rw [hc1]; rfl
  have hcu : ∀ y, cell (putV r1 x none) y =
      if y = x then none else (cell t y).map (repoint x k.parent) := fun y => by
    rw [cell_putV]; by_cases hy : y = x <;> simp [hy, okB_of_cell hcn, hc]
  refine ⟨?_, fun y z hy => ?_, fun y hy => ?_⟩
  · cases e : k.parent with
    | none => exact idxOk_put_none_root O1 hcn (by rw [hpx, e])
    | some p => exact idxOk_put_none O1 (by rw [hpx, e])
  · unfold parV at hy; rw [hcu] at hy ⊢
    split at hy
    · cases hy
    · rename_i hyx
      cases ey : cell t y with
      | none => rw [ey] at hy; cases hy
      | some ky =>
        rw [ey] at hy
        simp only [Option.map_some, Option.bind_some] at hy
        unfold repoint at hy
        split at hy
        · -- y was a child of x: it now names the parent of x
          rename_i hyp
          simp only at hy
          have hxz : parV t x = some z := by unfold parV; rw [hk]; exact hy
          have hzx : z ≠ x := fun e => I.idx.acyc x (DescV.child (e ▸ hxz))
          rw [if_neg hzx]
          have := I.held x z hxz
          cases e : cell t z
          · exact absurd e this
          · simp
        · rename_i hyp
          have hyz : parV t y = some z := by unfold parV; rw [ey]; exact hy
          have hzx : z ≠ x := fun e => hyp (e ▸ hy)
          rw [if_neg hzx]
          have := I.held y z hyz
          cases e : cell t z
          · exact absurd e this
          · simp
  · rw [addrB_putV, har]; rw [okB_putV, hok] at hy; exact I.cover y hy

/-- **Delete keeps the state invariant**, on every outcome. -/
theorem delete_inv (t : Tables) (clock : Std.U64) (c h : Std.U32) (I : CoreInv t)
    (hsz : 2 * total t + 2 ≤ Usize.max) :
    capabilities.core.relink.delete t clock c h ⦃ r =>
      CoreInv r.2.1 ∧ SameShape t r.2.1 ∧ CellsFrom t r.2.1 ⦄ := by
  unfold capabilities.core.relink.delete
  simp only [handle_ok_spec, get_spec, bind_tc_ok, lift]
  split
  · split
    · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩
    · rename_i k hk
      split
      · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩
      · have hto : ∀ z, k.parent = some z →
            addrB t z = true ∧ z ≠ ⟨c, h⟩ ∧ ¬ DescV t z ⟨c, h⟩ := by
          intro z hz
          have hpz : parV t ⟨c, h⟩ = some z := by unfold parV; rw [hk]; exact hz
          exact ⟨I.parAddr _ _ hpz, fun e => I.idx.acyc _ (e ▸ DescV.child hpz),
            fun hd => I.idx.acyc _ (descV_trans hd (DescV.child hpz))⟩
        step with reparent_spec t ⟨c, h⟩ k.parent I.idx hto hsz
        simp only [b2_post1, if_true, put_spec, bind_tc_ok]
        unfold capabilities.core.relink.tick
        simp only [lift, bind_tc_ok]
        split <;> exact ⟨inv_delete_put I hk b2_post2 b2_post4 b2_post5 b2_post7,
          shape_trans b2_post6 (shape_putV _ _ _),
          cellsFrom_putV' (cellsFrom_repoint b2_post7) _ _ (fun _ e => by cases e)⟩
  · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩

end NonosExtraction.CapCoreView
