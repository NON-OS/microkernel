/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Object creation refines `Formal.Cap.Step.create`**, on the extracted code
of `src/capabilities/core/create.rs`: a create that answers `Ok` writes the
root capability to the new object into an empty slot the caller mask
admits, as `createPost` does; one that answers `Err` changes nothing. The
specification ghost record of created objects lives in the base state, so
the step is a forward simulation (`createBase`). Premises: the object is not
yet created, its kind is not a process, the platform names its class, and
the caller acts, and for an endpoint or notification the caller is below its
quota (`make.rs` checks `room` before it calls `create`). It keeps the core invariant (`create_inv`).
-/

import NonosExtraction.CapCoreOneGenRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- `lands`: on `Ok`, the slot is valid and empty and the caller mask
    admits the class. -/
theorem lands_spec (t : Tables) (c dst : Std.U32) (cls : Std.U8) :
    capabilities.core.create.lands t c dst cls ⦃ r => r = .Ok () →
      okB t c dst = true ∧ cell t ⟨c, dst⟩ = none ∧
      liveN t c.val = true ∧ Formal.has (maskN t c.val) cls.val = true ⦄ := by
  unfold capabilities.core.create.lands
  simp only [live_spec, handle_ok_spec, get_spec, bind_tc_ok]
  split
  · split
    · rename_i hok
      split
      · simp
      · rename_i hdn
        step with admits_has t c cls
        split
        · rename_i hadm
          simp only [WP.spec_ok]
          intro _
          have hA := b3_post hadm
          refine ⟨hok, ?_, hA.1, hA.2⟩
          cases e : cell t ⟨c, dst⟩
          · rfl
          · rw [e] at hdn; simp at hdn
        · simp
    · simp
  · simp

/-- The base after `c` creates object `o` of `kind` with rights `r`. -/
def createBase (base : Formal.Cap.St) (c o : Nat) (kind : Formal.Cap.Kind) (r : Nat) :
    Formal.Cap.St :=
  let cr := Formal.Cap.setF base.created o (some (kind, r))
  { base with created := cr, made := Formal.Cap.charge base c kind }

theorem create_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c dst : Std.U32) (o : Std.U64)
    (kind cls : Std.U8) (rights : Std.U16) (hslots : P.slots = 4096)
    (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hfresh : base.created o.val = none) (hkind : kd kind ≠ .process)
    (hcls : P.classOf o.val (kd kind) = cls.val)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m, (abs kd base t clock).maskOf c.val = some m →
      base.made c.val < P.limitOf m) :
    capabilities.core.create.create t clock c dst o kind cls rights ⦃ r =>
      (r.1 = .Ok () → Formal.Cap.Step P (abs kd base t clock)
        (abs kd (createBase base c.val o.val (kd kind) rights.val) r.2.1 r.2.2)) ∧
      (r.1 ≠ .Ok () → r.2 = (t, clock)) ⦄ := by
  unfold capabilities.core.create.create
  step with lands_spec t c dst cls
  rcases r with _ | er
  swap
  · simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  obtain ⟨hok, hdn, hlive, hhas⟩ := r_post rfl
  simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok, lift]
  rcases hn : U64.checked_add clock 1#u64 with _ | n
  · simp
  simp only [put_spec]
  refine ⟨fun _ => ?_, fun h => absurd rfl h⟩
  have hokd := okB_facts hrow hok
  have hlands : Formal.Cap.Lands P (abs kd base t clock) ⟨c.val, dst.val⟩
      (P.classOf o.val (kd kind)) := by
    refine ⟨maskN t c.val, maskOf_abs kd base t clock _ hlive, hokd.2.1,
      by rw [hslots]; exact hokd.2.2, ?_, by rw [hcls]; exact hhas⟩
    have := lookup_abs_slot kd base t clock ⟨c, dst⟩; rw [hdn] at this; exact this
  generalize hR : ({ object := o, kind := kind, «class» := cls, rights := rights, badge := 0#u64, parent := none, born := clock } : Cap) = R
  have hc : ∀ y, cell (putV t ⟨c, dst⟩ (some R)) y = if y = ⟨c, dst⟩ then some R else cell t y :=
    fun y => by rw [cell_putV]; by_cases hy : y = ⟨c, dst⟩ <;> simp [hy, hok]
  have e : abs kd (createBase base c.val o.val (kd kind) rights.val) (putV t ⟨c, dst⟩ (some R)) n =
      Formal.Cap.createPost (abs kd base t clock) c.val o.val (kd kind) rights.val dst.val := by
    rw [abs_put kd _ clock n hc (rows_putV _ _ _)]
    unfold Formal.Cap.createPost Formal.Cap.St.tick
    subst hR
    simp only [Option.map_some, checked_add_some hn]
    rfl
  rw [e]
  have hfresh' : (abs kd base t clock).created o.val = none := hfresh
  exact Formal.Cap.Step.create _ c.val o.val (kd kind) rights.val dst.val hfresh' hkind hlands hacts hroom

/-- Writing a root capability into an empty slot keeps `CoreInv`. -/
theorem inv_put_root {t : Tables} (I : CoreInv t) {d : SlotRef} {X : Cap}
    (hok : okB t d.pid d.handle = true) (hd : cell t d = none) (hX : X.parent = none) :
    CoreInv (putV t d (some X)) := by
  have hcell : ∀ y, cell (putV t d (some X)) y = if y = d then some X else cell t y :=
    fun y => by rw [cell_putV]; by_cases hy : y = d <;> simp [hy, hok]
  refine ⟨idxOk_put_root I.idx hd hok (I.cover _ hok) hX, fun y z hy => ?_, fun y hy => ?_⟩
  · unfold parV at hy; rw [hcell] at hy ⊢
    split at hy
    · simp at hy; rw [hX] at hy; cases hy
    · have hz := I.held y z (by unfold parV; exact hy)
      split
      · simp
      · exact hz
  · rw [addrB_putV]; rw [okB_putV] at hy; exact I.cover y hy

/-- **Creation keeps a state `Good`** when the platform names the new
    the class of the object. -/
theorem create_good (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (t : Tables)
    (clock : Std.U64) (c dst : Std.U32) (o : Std.U64) (kind cls : Std.U8) (rights : Std.U16)
    (G : Good P kd t) (hcls : P.classOf o.val (kd kind) = cls.val) :
    capabilities.core.create.create t clock c dst o kind cls rights ⦃ r => Good P kd r.2.1 ⦄ := by
  unfold capabilities.core.create.create
  step with lands_spec t c dst cls
  rcases r with _ | er
  swap
  · simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from, G]
  obtain ⟨hok, hdn, _, _⟩ := r_post rfl
  simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok, lift]
  rcases U64.checked_add clock 1#u64 with _ | n
  · simpa using G
  simp only [put_spec]
  generalize hR : ({ object := o, kind := kind, «class» := cls, rights := rights, badge := 0#u64, parent := none, born := clock } : Cap) = R
  have hpar : R.parent = none := by rw [← hR]
  have hs := shape_putV t ⟨c, dst⟩ (some R)
  refine ⟨inv_put_root G.inv hok hdn hpar, rows_bound_shape hs G.rows,
    by rw [hs.1]; exact G.tables, fun y k hk => ?_⟩
  rw [cell_putV] at hk
  split at hk
  · cases hk; rw [← hR]; exact hcls
  · exact G.classes y k hk

#print axioms create_refines
#print axioms create_good

end NonosExtraction.CapCoreView
