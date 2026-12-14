/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Making an object puts its root through `Step.create` (F-6, F-7).** The
extracted `make_steps::root` of `src/capabilities/core/make_steps.rs`, the
step of `core::make` that writes the root capability. `rightsV`: the
rights of the root by kind, every right of an endpoint (Send, Recv,
Grant) or of a notification (Signal, Wait), none for another kind;
`rights_spec`: `rights_of` computes it. `root_as`: a root that answers
`Ok` is one specification step labelled `.create c o kind rights dst`,
taken by `c`, under the premises of `create_as` with the IPC class; one
refused changes nothing. `make_refines` (`MakeRefinement.lean`) carries
it to the whole of `core::make`.
-/

import NonosExtraction.CapCoreCreateAsRefinement
import NonosExtraction.CapCoreIpcRightsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The rights of the root capability of a made object, by kind. -/
def rightsV (kind : Std.U8) : Option Std.U16 :=
  if kind = 3#u8 then some 7#u16 else if kind = 4#u8 then some 3#u16 else none

theorem rights_spec (kind : Std.U8) :
    capabilities.core.make_steps.rights_of kind = ok (rightsV kind) := by
  unfold capabilities.core.make_steps.rights_of rightsV
  split
  · simp [right_send, right_recv, right_grant, lift]; rfl
  · simp [right_signal, right_wait, lift]; rfl
  · rename_i h3 h4
    have e3 : kind ≠ 3#u8 := fun e => h3 e
    have e4 : kind ≠ 4#u8 := fun e => h4 e
    simp [e3, e4]

theorem rightsV_kind {kind : Std.U8} {r : Std.U16} (h : rightsV kind = some r) :
    kind = 3#u8 ∨ kind = 4#u8 := by
  unfold rightsV at h
  by_cases h3 : kind = 3#u8
  · exact Or.inl h3
  · by_cases h4 : kind = 4#u8
    · exact Or.inr h4
    · simp [h3, h4] at h

/-- **`root` is `Step.create`, labelled.** -/
theorem root_as (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c dst : Std.U32) (o : Std.U64)
    (kind : Std.U8) (hslots : P.slots = 4096) (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hkd : KindsNamed kd) (hfresh : base.created o.val = none)
    (hcls : P.classOf o.val (kd kind) = 3)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m, (abs kd base t clock).maskOf c.val = some m →
      base.made c.val < P.limitOf m) :
    capabilities.core.make_steps.root t clock c dst o kind ⦃ r =>
      (r.1 = .Ok () → ∃ rights, rightsV kind = some rights ∧
        Formal.Cap.StepAs P (abs kd base t clock)
          (abs kd (createBase base c.val o.val (kd kind) rights.val) r.2.1 r.2.2)
          (.create c.val o.val (kd kind) rights.val dst.val)) ∧
      (r.1 ≠ .Ok () → r.2 = (t, clock)) ⦄ := by
  unfold capabilities.core.make_steps.root
  rw [rights_spec]
  simp only [bind_tc_ok]
  rcases hv : rightsV kind with _ | rights
  · simp
  · have hk : kd kind ≠ .process := by
      rcases rightsV_kind hv with e | e <;> rw [e]
      · rw [show (3#u8 : Std.U8) = capabilities.core.types.KIND_ENDPOINT by
        unfold capabilities.core.types.KIND_ENDPOINT; rfl, hkd.1]; simp
      · rw [show (4#u8 : Std.U8) = capabilities.core.types.KIND_NOTIFICATION by
        unfold capabilities.core.types.KIND_NOTIFICATION; rfl, hkd.2]; simp
    simp only
    apply WP.spec_bind (create_as P kd base t clock c dst o kind capabilities.core.make.CLASS_IPC rights
      hslots hrow hfresh hk (by rw [hcls]; unfold capabilities.core.make.CLASS_IPC; rfl) hacts hroom)
    rintro ⟨r, t1, k1⟩ ⟨h1, h2⟩
    simp only at h1 h2
    cases r with
    | Ok u =>
      cases u
      refine (WP.spec_ok _).mpr ⟨fun _ => ⟨rights, rfl, h1 rfl⟩, fun e => absurd rfl e⟩
    | Err e =>
      refine (WP.spec_ok _).mpr ⟨fun h => (by cases h), fun _ => h2 (by intro h; cases h)⟩

#print axioms rights_spec
#print axioms rightsV_kind
#print axioms root_as

end NonosExtraction.CapCoreView
