/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Move keeps the state invariant of the core (`move_inv`), on the extracted code of
`src/capabilities/core/relink.rs`, when the tables' slots twice over fit in a
`usize`: the children of the source are handed to the destination, the source is
emptied, and the destination filled under the parent of the source. A chain
after the move maps back to one before it (`descV_unmove`), so no capability
becomes derived from itself.
-/

import NonosExtraction.CapCoreInvDeleteRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem descV_unmove {t u : Tables} {s d : SlotRef}
    (hp : ∀ y z, parV u y = some z → parV t y = some (if z = d then s else z))
    (hd : cell u d = none) {a b : SlotRef} (h : DescV u a b) :
    DescV t a (if b = d then s else b) := by
  induction h with
  | child hab => exact DescV.child (hp _ _ hab)
  | @up w b' hw hwb ih =>
    have hwd : w ≠ d := fun e => by
      have := cell_of_parV hwb; rw [e] at this; exact this hd
    rw [if_neg hwd] at ih
    exact DescV.up ih (hp _ _ hwb)

theorem inv_move_put {t r1 : Tables} (I : CoreInv t) {s d : SlotRef} {k : Cap}
    (hk : cell t s = some k) (hdn : cell t d = none) (hokd : okB t d.pid d.handle = true)
    (hsd : s ≠ d) (O1 : IdxOk r1) (hok : ∀ pid h, okB r1 pid h = okB t pid h)
    (har : ∀ y, addrB r1 y = addrB t y)
    (hc : ∀ y, cell r1 y = (cell t y).map (repoint s (some d))) :
    CoreInv (putV (putV r1 s none) d (some k)) := by
  have hks : k.parent ≠ some s := fun e =>
    I.idx.acyc s (DescV.child (by unfold parV; rw [hk]; exact e))
  have hc1 : cell r1 s = some k := by rw [hc, hk]; simp [repoint, hks]
  have hcn : cell r1 s ≠ none := by rw [hc1]; simp
  have hpx : parV r1 s = k.parent := by unfold parV; rw [hc1]; rfl
  have O2 : IdxOk (putV r1 s none) := by
    cases e : k.parent with
    | none => exact idxOk_put_none_root O1 hcn (by rw [hpx, e])
    | some p => exact idxOk_put_none O1 (by rw [hpx, e])
  have hc2 : ∀ y, cell (putV r1 s none) y =
      if y = s then none else (cell t y).map (repoint s (some d)) := fun y => by
    rw [cell_putV]; by_cases hy : y = s <;> simp [hy, okB_of_cell hcn, hc]
  have hd2 : cell (putV r1 s none) d = none := by rw [hc2, if_neg (Ne.symm hsd), hdn]; rfl
  have hok2 : okB (putV r1 s none) d.pid d.handle = true := by rw [okB_putV, hok]; exact hokd
  have har2 : ∀ y, addrB (putV r1 s none) y = addrB t y := fun y => by rw [addrB_putV, har]
  -- the parents after the children of the source moved
  have hp2 : ∀ y z, parV (putV r1 s none) y = some z →
      parV t y = some (if z = d then s else z) := by
    intro y z hy
    unfold parV at hy; rw [hc2] at hy
    split at hy
    · cases hy
    · cases ey : cell t y with
      | none => rw [ey] at hy; cases hy
      | some ky =>
        rw [ey] at hy
        simp only [Option.map_some, Option.bind_some] at hy
        unfold repoint at hy
        split at hy
        · rename_i hys; simp only at hy; cases hy
          unfold parV; rw [ey]; simp [hys]
        · rename_i hys
          have hzd : z ≠ d := fun e => by
            have hyz : parV t y = some z := by unfold parV; rw [ey]; exact hy
            have := I.held y z hyz; rw [e] at this; exact this hdn
          rw [if_neg hzd]; unfold parV; rw [ey]; exact hy
  have hcell3 : ∀ y, cell (putV (putV r1 s none) d (some k)) y =
      if y = d then some k else cell (putV r1 s none) y := fun y => by
    rw [cell_putV]; by_cases hy : y = d <;> simp [hy, hok2]
  refine ⟨?_, fun y z hy => ?_, fun y hy => ?_⟩
  · cases e : k.parent with
    | none => exact idxOk_put_root O2 hd2 hok2 (by rw [har2]; exact I.cover d hokd) e
    | some p =>
      have hph : cell t p ≠ none := I.held s p (by unfold parV; rw [hk]; exact e)
      have hpd : p ≠ d := fun e2 => hph (e2 ▸ hdn)
      refine idxOk_put_fill O2 hd2 hok2 (by rw [har2]; exact I.cover d hokd) e
        (by rw [har2]; exact I.idx.addr p hph) hpd (fun h => ?_)
      have h1 := descV_unmove hp2 hd2 h
      rw [if_pos rfl] at h1
      exact I.idx.acyc s (descV_trans (DescV.child (by unfold parV; rw [hk]; exact e)) h1)
  · unfold parV at hy; rw [hcell3] at hy ⊢
    split at hy
    · -- the destination: the parent of the source, held and not moved
      simp only [Option.bind_some] at hy
      have hph : cell t z ≠ none := I.held s z (by unfold parV; rw [hk]; exact hy)
      have hzd : z ≠ d := fun e2 => hph (e2 ▸ hdn)
      have hzs : z ≠ s := fun e2 => hks (e2 ▸ hy)
      rw [if_neg hzd, hc2, if_neg hzs]
      cases e : cell t z
      · exact absurd e hph
      · simp
    · have hyz := hp2 y z (by unfold parV; exact hy)
      split
      · simp
      · rename_i hzd
        rw [if_neg hzd] at hyz
        have hph := I.held y z hyz
        have hzs : z ≠ s := fun e2 => by
          rw [hc2] at hy
          split at hy
          · cases hy
          · cases ey : cell t y with
            | none => rw [ey] at hy; cases hy
            | some ky =>
              rw [ey] at hy
              simp only [Option.map_some, Option.bind_some] at hy
              unfold repoint at hy
              split at hy
              · simp only at hy; cases hy; exact hzd rfl
              · rename_i hys; exact hys (e2 ▸ hy)
        rw [hc2, if_neg hzs]
        cases e : cell t z
        · exact absurd e hph
        · simp
  · rw [addrB_putV, har2]; rw [okB_putV, okB_putV, hok] at hy; exact I.cover y hy

/-- **Move keeps the state invariant**, on every outcome. -/
theorem move_inv (t : Tables) (clock : Std.U64) (c hs hd : Std.U32) (I : CoreInv t)
    (hsz : 2 * total t + 2 ≤ Usize.max) :
    capabilities.core.relink.move_cap t clock c hs hd ⦃ r =>
      CoreInv r.2.1 ∧ SameShape t r.2.1 ∧ CellsFrom t r.2.1 ⦄ := by
  unfold capabilities.core.relink.move_cap
  simp only [handle_ok_spec, get_spec, bind_tc_ok, lift]
  split
  · split
    · rename_i hod
      split
      · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩
      · rename_i hne
        split
        · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩
        · rename_i k hk
          split
          · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩
          · rename_i hdn
            have hdnone : cell t ⟨c, hd⟩ = none := by
              cases e : cell t ⟨c, hd⟩
              · rfl
              · rw [e] at hdn; simp at hdn
            have hsd : (⟨c, hs⟩ : SlotRef) ≠ ⟨c, hd⟩ := fun e => hne (by cases e; rfl)
            step with admits_has t c k.class
            split
            · split
              · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩
              · have hto : ∀ z, some (⟨c, hd⟩ : SlotRef) = some z →
                    addrB t z = true ∧ z ≠ ⟨c, hs⟩ ∧ ¬ DescV t z ⟨c, hs⟩ := by
                  intro z hz
                  cases hz
                  exact ⟨I.cover _ hod, Ne.symm hsd, fun h => descV_occupied h hdnone⟩
                step with reparent_spec t ⟨c, hs⟩ (some ⟨c, hd⟩) I.idx hto hsz
                simp only [b5_post1, if_true, put_spec, bind_tc_ok, hk]
                unfold capabilities.core.relink.tick
                simp only [lift, bind_tc_ok]
                split <;> exact ⟨inv_move_put I hk hdnone hod hsd b5_post2 b5_post4 b5_post5 b5_post7,
                  shape_trans b5_post6 (shape_trans (shape_putV _ _ _) (shape_putV _ _ _)),
                  cellsFrom_putV' (cellsFrom_putV' (cellsFrom_repoint b5_post7) _ _
                    (fun _ e => by cases e)) _ _
                    (fun _ e => by cases e; exact ⟨_, _, hk, rfl, rfl, rfl⟩)⟩
            · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩
    · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩
  · simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩

end NonosExtraction.CapCoreView
