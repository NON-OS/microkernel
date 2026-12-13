/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Object creation is the specification step `.create`**, on the extracted
code of `src/capabilities/core/create.rs` (`create_as`): a create that
answers `Ok` is a `Formal.Cap.Step.create` labelled with the call, so the
step names its actor, the creating process; one that answers `Err` changes
nothing. `CapCoreCreateRefinement.lean` states the unlabelled form,
`create_refines`, from it; `CreatePairRefinement.lean` uses the label.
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

theorem create_as (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c dst : Std.U32) (o : Std.U64)
    (kind cls : Std.U8) (rights : Std.U16) (hslots : P.slots = 4096)
    (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hfresh : base.created o.val = none) (hkind : kd kind ≠ .process)
    (hcls : P.classOf o.val (kd kind) = cls.val)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m, (abs kd base t clock).maskOf c.val = some m →
      base.made c.val < P.limitOf m) :
    capabilities.core.create.create t clock c dst o kind cls rights ⦃ r =>
      (r.1 = .Ok () → Formal.Cap.StepAs P (abs kd base t clock)
        (abs kd (createBase base c.val o.val (kd kind) rights.val) r.2.1 r.2.2)
        (.create c.val o.val (kd kind) rights.val dst.val)) ∧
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
  exact ⟨Formal.Cap.Step.create _ c.val o.val (kd kind) rights.val dst.val hfresh' hkind hlands hacts hroom,
    Formal.Cap.Does.create (a1 := hfresh') (a2 := hkind) (a3 := hlands) (a4 := hacts) (a5 := hroom)⟩

#print axioms create_as

end NonosExtraction.CapCoreView
