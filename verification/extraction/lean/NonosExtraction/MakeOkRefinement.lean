/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`core::make` returns** (F-6, F-7). `make_ok`: under the premises
of `make_refines` and `SameLen`, `make` (src/capabilities/core/make.rs),
as Aeneas extracted it, returns. The owner check returns (`owned_ok`), an
owned pid has a table (`owned_live`), `lands`, `limit_for`, `pick` and the
sweep return (`lands_spec`, `limit_ok`, `pick_fresh`, `sweep_inv`),
and `place` returns for an id `pick` hands out (`place_ok`, from
`place_as`).
-/
import NonosExtraction.MakeRefinement
import NonosExtraction.MakePlaceOkRefinement
import NonosExtraction.LenMakeRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
open NonosExtraction.ObjList (idOf)
open NonosExtraction.SpaceMember (SameLen owned_ok)

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem make_ok (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize)
    (kind : Std.U8) (dst : Std.U32) (S : Nat → Nat → Prop) (hslots : P.slots = 4096)
    (hrow : ∀ T ∈ (tabs h).val, T.slots.length ≤ 4096) (hkd : KindsNamed kd)
    (hcls : ∀ o, P.classOf o (kd kind) = 3)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m,
      (absI kd base (tabs h) h.ipc h.clock).maskOf pid.val = some m →
      base.made pid.val < P.limitOf m)
    (I : ObjInv h.objects S)
    (hcr : ∀ o, base.created o ≠ none → ∃ g i, o = idOf g i ∧ i < 65536 ∧ S g i)
    (hp : pid.val + 1 ≤ Usize.max) (hl : SameLen h) :
    ∃ r, capabilities.core.make.make h pid key kind dst = ok r := by
  have hpl := place_ok P kd base h pid dst kind S hslots hrow hkd hcls hacts hroom hcr
  obtain ⟨b, hb⟩ := owned_ok h pid key hl
  unfold capabilities.core.make.make
  rw [hb]; simp only [bind_tc_ok]
  cases b with
  | false => exact ⟨_, rfl⟩
  | true =>
    have hpt : (UScalar.cast .Usize pid).val < h.tables.length := by
      rw [cast_u32_usize]; exact lt_of_liveB (owned_live h pid key hb)
    simp only [if_true, rights_spec, bind_tc_ok]
    split
    · exact ⟨_, rfl⟩
    obtain ⟨r, hr, -⟩ := WP.spec_imp_exists
      (lands_spec h.tables.deref pid dst capabilities.core.make.CLASS_IPC)
    rw [hr]; simp only [bind_tc_ok]
    split
    rotate_left
    · exact ⟨_, rfl⟩
    split
    · exact ⟨_, rfl⟩
    obtain ⟨l, hlm⟩ := limit_ok (h.tables.val[(UScalar.cast .Usize pid).val]'hpt).mask
    simp only [lift, bind_tc_ok, alloc.vec.Vec.index_slice_index]
    rw [iu_eq _ _ hpt]; simp only [bind_tc_ok]; rw [hlm]; simp only [bind_tc_ok]
    obtain ⟨⟨r1, o1, q⟩, hpk, hP⟩ := WP.spec_imp_exists (pick_fresh h.objects h.quota pid kind l S I hp)
    rw [hpk]; simp only [bind_tc_ok]
    cases r1 with
    | Ok id =>
      obtain ⟨g, i, hid, hi, -, hn, I1, -⟩ := hP
      exact hpl { h with objects := o1, quota := q } _ id g i rfl rfl I1 hid hi hn
    | Err _ =>
      obtain ⟨I1, -⟩ := hP
      simp only at I1
      obtain ⟨⟨fr, o2, i1, n, q1⟩, hsw, hS⟩ := WP.spec_imp_exists
        (NonosExtraction.CapObjects.sweep_inv o1 h.tables.deref h.ipc h.notes h.waits.note.deref q S I1)
      obtain ⟨I2, -⟩ := hS
      obtain ⟨⟨r2, o3, q2⟩, hpk2, hP2⟩ := WP.spec_imp_exists (pick_fresh o2 q1 pid kind l S I2 hp)
      show ∃ r, (do
        let (_, o2, i1, n, q1) ← capabilities.core.sweep.sweep o1 h.tables.deref h.ipc h.notes
          h.waits.note.deref q
        let (r2, o3, q2) ← capabilities.core.make_steps.pick o2 q1 pid kind l
        match r2 with
          | core.result.Result.Ok id =>
            capabilities.core.make.place
              { h with objects := o3, quota := q2, ipc := i1, notes := n } pid dst id kind
          | core.result.Result.Err _ =>
            ok (r2, { h with objects := o3, quota := q2, ipc := i1, notes := n })) = ok r
      rw [hsw]; simp only [bind_tc_ok]
      show ∃ r, (do
        let (r2, o3, q2) ← capabilities.core.make_steps.pick o2 q1 pid kind l
        match r2 with
          | core.result.Result.Ok id =>
            capabilities.core.make.place
              { h with objects := o3, quota := q2, ipc := i1, notes := n } pid dst id kind
          | core.result.Result.Err _ =>
            ok (r2, { h with objects := o3, quota := q2, ipc := i1, notes := n })) = ok r
      rw [hpk2]; simp only [bind_tc_ok]
      cases r2 with
      | Ok id =>
        obtain ⟨g, i, hid, hi, -, hn, I3, -⟩ := hP2
        exact hpl { h with objects := o3, quota := q2, ipc := i1, notes := n } _ id g i rfl rfl I3
          hid hi hn
      | Err _ => exact ⟨_, rfl⟩

end NonosExtraction.CapCoreView

#print axioms NonosExtraction.CapCoreView.make_ok
