/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Placing a new object** (F-6, F-7), the tail of `core::make` in
`src/capabilities/core/make.rs`. `place_as`: under the premises of
`root_as` for the id, `place` returns; when it answers `Ok`, it answers
that id and its tables and clock are one specification step labelled
`.create`; when it refuses, its tables and clock are those it was given
and the object is given back. Either way `ObjInv` holds for the same
pairs, and the thread, space, inbox and reply vectors are unchanged.
-/

import NonosExtraction.CapCoreRootRefinement
import NonosExtraction.CapCoreLifeRunRefinement
import NonosExtraction.ObjectsSweepRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem place_as (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h : capabilities.core.life.Held) (pid dst : Std.U32) (id : Std.U64) (kind : Std.U8)
    (S : Nat → Nat → Prop) (hslots : P.slots = 4096)
    (hrow : ∀ T ∈ (tabs h).val, T.slots.length ≤ 4096) (hkd : KindsNamed kd)
    (hfresh : base.created id.val = none) (hcls : P.classOf id.val (kd kind) = 3)
    (hacts : Formal.Cap.Acts (abs kd base (tabs h) h.clock) pid.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m, (abs kd base (tabs h) h.clock).maskOf pid.val =
      some m → base.made pid.val < P.limitOf m)
    (I : ObjInv h.objects S) :
    capabilities.core.make.place h pid dst id kind ⦃ r =>
      (match r.1 with
        | .Ok x => x = id ∧ ∃ rights, rightsV kind = some rights ∧
            Formal.Cap.StepAs P (abs kd base (tabs h) h.clock)
              (abs kd (createBase base pid.val id.val (kd kind) rights.val) (tabs r.2) r.2.clock)
              (.create pid.val id.val (kd kind) rights.val dst.val)
        | .Err _ => tabs r.2 = tabs h ∧ r.2.clock = h.clock) ∧
      ObjInv r.2.objects S ∧ { r.2.ipc with queues := h.ipc.queues } = h.ipc ∧
      r.2.waits = h.waits ⦄ := by
  have hix : (ixV id).val < 65536 := by
    have ha : (id &&& 65535#u64).val ≤ 65535 := by
      rw [UScalar.val_and]; exact Nat.and_le_right
    unfold ixV
    rw [UScalar.cast_val_mod_pow_of_inBounds_eq _ _ (by
      simp only [UScalarTy.numBits]
      cases System.Platform.numBits_eq <;> rename_i e <;> rw [e] <;> omega)]
    omega
  unfold capabilities.core.make.place
  simp only [ix_spec, bind_tc_ok]
  apply WP.spec_bind (Pₘ := fun _ => True)
  · split
    · step*; rfl
    · exact (WP.spec_ok _).mpr trivial
  intro v _
  apply WP.spec_bind (Pₘ := fun _ => True)
  · split
    · step*
    · exact (WP.spec_ok _).mpr trivial
  intro v1 _
  simp only [lift, alloc.vec.Vec.deref_mut, bind_tc_ok]
  apply WP.spec_bind (root_as P kd base (tabs h) h.clock pid dst id kind hslots hrow hkd hfresh
    hcls hacts hroom)
  rintro ⟨r, s1, c1⟩ ⟨hok, herr⟩
  have hipc : ∀ qs : alloc.vec.Vec capabilities.core.ipc.types.Queue,
      ({ ({ h.ipc with queues := qs } : capabilities.core.ipc.types.Ipc) with
        queues := h.ipc.queues } : capabilities.core.ipc.types.Ipc) = h.ipc := fun _ => rfl
  cases r with
  | Ok u =>
    obtain ⟨rights, hr, hs⟩ := hok rfl
    exact (WP.spec_ok _).mpr ⟨⟨rfl, rights, hr, hs⟩, I, hipc v, rfl⟩
  | Err e =>
    obtain ⟨hs, hc⟩ := Prod.mk.inj (herr (by simp))
    obtain ⟨o', ho, I', -⟩ := NonosExtraction.CapObjects.give_back_inv h.objects S id I
    obtain ⟨q', hq⟩ := NonosExtraction.CapObjects.quota_release_ok h.quota (ixV id)
    simp only [ho, hq, bind_tc_ok]
    refine (WP.spec_ok _).mpr ⟨⟨?_, hc⟩, I', hipc v, rfl⟩
    subst hs; rfl

#print axioms place_as

end NonosExtraction.CapCoreView
