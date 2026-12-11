/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

IPC transfer keeps the capability core state invariant (`transfer_inv`),
on the extracted code of `src/capabilities/core/ipc/transfer.rs`: the one
capability it writes lands in an empty, addressable slot with a held parent,
the tables keep their shape, and the new capability names the object, kind
and class of the one it was copied from. So transfer keeps `Good`
(`transfer_good`).
-/

import NonosExtraction.CapCoreIpcShapeStepRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- Writing a child of a held capability into an empty slot keeps `CoreInv`. -/
theorem inv_put_child {t : Tables} (I : CoreInv t) {s d : SlotRef} {k X : Cap}
    (hok : okB t d.pid d.handle = true) (hk : cell t s = some k) (hd : cell t d = none)
    (hX : X.parent = some s) : CoreInv (putV t d (some X)) := by
  have hsn : cell t s ≠ none := by rw [hk]; simp
  have hsd : s ≠ d := fun e => by rw [e, hd] at hk; cases hk
  have hcell : ∀ y, cell (putV t d (some X)) y = if y = d then some X else cell t y :=
    fun y => by rw [cell_putV]; by_cases hy : y = d <;> simp [hy, hok]
  refine ⟨idxOk_put_new I.idx hd hok (I.cover _ hok) hX hsn
    (fun y hy => I.held y _ hy hd), fun y z hy => ?_, fun y hy => ?_⟩
  · unfold parV at hy; rw [hcell] at hy ⊢
    split at hy
    · simp at hy; rw [hX] at hy; cases hy
      rw [if_neg hsd]; exact hsn
    · split
      · simp
      · exact I.held y z (by unfold parV; exact hy)
  · rw [addrB_putV]; rw [okB_putV] at hy; exact I.cover y hy

theorem transfer_inv (t : Tables) (ipc : Ipc) (clock : Std.U64) (c ep src : Std.U32)
    (I : CoreInv t) (S : IpcShape ipc) :
    capabilities.core.ipc.transfer.transfer t ipc clock c ep src ⦃ r =>
      CoreInv r.2.1 ∧ SameShape t r.2.1 ∧ CellsFrom t r.2.1 ⦄ := by
  have base : CoreInv t ∧ SameShape t t ∧ CellsFrom t t := ⟨I, shape_refl t, cellsFrom_refl t⟩
  unfold capabilities.core.ipc.transfer.transfer
  simp only [right_send, right_grant, bind_tc_ok]
  step with endpoint_spec t ipc c ep 1#u16
  rcases r with ke | er
  swap
  · simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from, base]
  obtain ⟨_, _, _, _, hq, _⟩ := r_post ke rfl
  simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok, lift, space_of_spec,
    handle_ok_spec, get_spec]
  split
  · simpa using base
  split
  swap
  · simpa using base
  split
  · simpa using base
  rename_i k hk
  step with peek_spec ipc ke.object hq (fun x hx => S.heads _ x hx)
  rcases o1 with _ | ⟨r2, land⟩
  · simp [core.option.Option.ok_or,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from, base]
  simp only [core.option.Option.ok_or, bind_tc_ok]
  show WP.spec (if land = 0#u32 then _ else _) _
  split
  · simpa using base
  split
  swap
  · simpa using base
  rename_i hod
  split
  · simpa using base
  rename_i hdn
  step with admits_has t (spaceV ipc r2) k.class
  split
  swap
  · simpa using base
  unfold capabilities.core.ipc.rule.tick
  simp only [lift, bind_tc_ok]
  rcases hn : U64.checked_add clock 1#u64 with _ | n
  · simp [core.option.Option.ok_or,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from, base]
  simp only [core.option.Option.ok_or, bind_tc_ok, put_spec, WP.spec_ok]
  have hdnone : cell t ⟨spaceV ipc r2, land⟩ = none := by
    cases e : cell t ⟨spaceV ipc r2, land⟩
    · rfl
    · rw [e] at hdn; simp at hdn
  refine ⟨inv_put_child I hod hk hdnone rfl, shape_putV _ _ _, ?_⟩
  apply cellsFrom_derive hk
  exact ⟨rfl, rfl, rfl⟩

/-- **Transfer keeps a state `Good`.** -/
theorem transfer_good (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (t : Tables)
    (ipc : Ipc) (clock : Std.U64) (c ep src : Std.U32) (G : Good P kd t) (S : IpcShape ipc) :
    capabilities.core.ipc.transfer.transfer t ipc clock c ep src ⦃ r => Good P kd r.2.1 ⦄ := by
  apply WP.spec_mono (transfer_inv t ipc clock c ep src G.inv S)
  rintro r ⟨I, hs, hf⟩
  exact ⟨I, rows_bound_shape hs G.rows, by rw [hs.1]; exact G.tables, classes_from G.classes hf⟩

#print axioms transfer_good

end NonosExtraction.CapCoreView
