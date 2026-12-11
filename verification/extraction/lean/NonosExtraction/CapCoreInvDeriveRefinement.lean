/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The state invariant of the capability core (`CoreInv`): the derivation index is
well-formed, every parent a capability names is held, and every valid handle
has an index entry. Copy and Mint keep it (`derive_inv`), on the extracted
code of `src/capabilities/core/derive.rs`.
-/

import NonosExtraction.CapCoreStepRefinement
import NonosExtraction.CapCoreRootStepRefinement
import NonosExtraction.CapCoreShapeRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- Every parent a capability names is held. -/
def ParHeld (t : Tables) : Prop := ∀ y z, parV t y = some z → cell t z ≠ none

structure CoreInv (t : Tables) : Prop where
  idx : IdxOk t
  held : ParHeld t
  cover : LinksCover t

theorem CoreInv.parAddr {t : Tables} (I : CoreInv t) : ParAddr t :=
  fun y z h => I.idx.addr z (I.held y z h)

theorem inv_derive_put {t : Tables} (I : CoreInv t) {c hs hd : Std.U32} {k X : Cap}
    (hok : okB t c hd = true) (hne : ¬ hs = hd) (hk : cell t ⟨c, hs⟩ = some k)
    (hdn : ¬ core.option.Option.is_some (cell t ⟨c, hd⟩) = true)
    (hX : X.parent = some ⟨c, hs⟩) : CoreInv (putV t ⟨c, hd⟩ (some X)) := by
  have hdnone : cell t ⟨c, hd⟩ = none := by
    cases e : cell t ⟨c, hd⟩
    · rfl
    · rw [e] at hdn; simp [core.option.Option.is_some] at hdn
  have hsn : cell t ⟨c, hs⟩ ≠ none := by rw [hk]; simp
  have hsd : (⟨c, hs⟩ : SlotRef) ≠ ⟨c, hd⟩ := fun e => hne (by cases e; rfl)
  have hcell : ∀ y, cell (putV t ⟨c, hd⟩ (some X)) y = if y = ⟨c, hd⟩ then some X else cell t y :=
    fun y => by rw [cell_putV]; by_cases hy : y = ⟨c, hd⟩ <;> simp [hy, hok]
  refine ⟨idxOk_put_new I.idx hdnone hok (I.cover _ hok) hX hsn
    (fun y hy => I.held y _ hy hdnone), fun y z hy => ?_, fun y hy => ?_⟩
  · unfold parV at hy; rw [hcell] at hy ⊢
    split at hy
    · simp at hy; rw [hX] at hy; cases hy
      rw [if_neg hsd]; exact hsn
    · split
      · simp
      · exact I.held y z (by unfold parV; exact hy)
  · rw [addrB_putV]; rw [okB_putV] at hy; exact I.cover y hy

theorem cellsFrom_derive {t : Tables} {s d : SlotRef} {k X : Cap} (hk : cell t s = some k)
    (hX : X.object = k.object ∧ X.kind = k.kind ∧ X.class = k.class) :
    CellsFrom t (putV t d (some X)) :=
  cellsFrom_putV _ _ _ (fun _ e => by cases e; exact ⟨s, k, hk, hX⟩)

/-- **Copy and Mint keep the state invariant**, on every outcome. -/
theorem derive_inv (t : Tables) (clock : Std.U64) (c hs hd : Std.U32) (rights : Std.U16)
    (badge : Option Std.U64) (I : CoreInv t) :
    capabilities.core.derive.derive t clock c hs hd rights badge ⦃ r =>
      CoreInv r.2.1 ∧ SameShape t r.2.1 ∧ CellsFrom t r.2.1 ⦄ := by
  unfold capabilities.core.derive.derive
  rcases badge with _ | b
  all_goals simp only [handle_ok_spec, get_spec, bind_tc_ok, lift, put_spec]
  all_goals repeat' (first | split | (step with admits_has t c _))
  all_goals
    first
    | (simp only [WP.spec_ok]; exact ⟨I, shape_refl t, cellsFrom_refl t⟩)
    | (simp only [WP.spec_ok]
       refine ⟨inv_derive_put I (by assumption) (by assumption) (by assumption) (by assumption) rfl,
         shape_putV _ _ _, ?_⟩
       apply cellsFrom_derive
       · assumption
       · exact ⟨rfl, rfl, rfl⟩)

end NonosExtraction.CapCoreView
