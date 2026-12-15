/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`core::make` refines `Step.create`** (F-6, F-7), over the extraction of
`src/capabilities/core/make.rs` with the allocator, the sweep and the
capability core. `make_refines`: when `make` returns, from `ObjInv` and
`Created base S` (`MakeCreatedRefinement.lean`), an `Ok id` is
one specification step labelled `.create` of a fresh id, and a refusal
leaves the tables and the clock as they were. Either way the
allocator invariant holds after it, for the pairs handed out before and
at most the one it handed out, `Created` holds of the base after it,
and of the IPC state only the queues change, so the IPC abstraction is
the one before.
-/

import NonosExtraction.MakePostRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
open NonosExtraction.ObjList (idOf)

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem make_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize)
    (kind : Std.U8) (dst : Std.U32) (S : Nat → Nat → Prop)
    (res : core.result.Result Std.U64 capabilities.core.make.MakeError)
    (h' : capabilities.core.life.Held) (hslots : P.slots = 4096)
    (hrow : ∀ T ∈ (tabs h).val, T.slots.length ≤ 4096) (hkd : KindsNamed kd)
    (hcls : ∀ o, P.classOf o (kd kind) = 3)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m,
      (absI kd base (tabs h) h.ipc h.clock).maskOf pid.val = some m →
      base.made pid.val < P.limitOf m)
    (I : ObjInv h.objects S)
    (hcr : Created base S)
    (hp : pid.val + 1 ≤ Usize.max)
    (e : capabilities.core.make.make h pid key kind dst = ok (res, h')) :
    MakePost P kd base h pid kind dst S res h' := by
  have hplace := place_post P kd base h pid dst kind S res h' hslots hrow hkd hcls hacts hroom hcr
  -- A refusal before anything is taken leaves `h` as it was.
  have hstay : ∀ e', res = .Err e' → h' = h →
      MakePost P kd base h pid kind dst S res h' := by
    rintro e' rfl rfl
    exact ⟨⟨rfl, rfl⟩, rfl, rfl, S, fun _ _ x => x, I, hcr⟩
  unfold capabilities.core.make.make at e
  obtain ⟨b, -, e⟩ := bind_ok_inv e
  cases b with
  | false =>
    simp only [Bool.false_eq_true, if_false, ok.injEq, Prod.mk.injEq] at e
    exact hstay _ e.1.symm e.2.symm
  | true =>
    simp only [if_true, rights_spec, bind_tc_ok] at e
    split at e
    · simp only [ok.injEq, Prod.mk.injEq] at e; exact hstay _ e.1.symm e.2.symm
    obtain ⟨r, -, e⟩ := bind_ok_inv e
    split at e
    rotate_left
    · simp only [ok.injEq, Prod.mk.injEq] at e; exact hstay _ e.1.symm e.2.symm
    split at e
    · simp only [ok.injEq, Prod.mk.injEq] at e; exact hstay _ e.1.symm e.2.symm
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨limit, -, e⟩ := bind_ok_inv e
    obtain ⟨⟨r1, o1, q⟩, hpk, e⟩ := bind_ok_inv e
    have hP := spec_of (pick_fresh h.objects h.quota pid kind limit S I hp) hpk
    cases r1 with
    | Ok id =>
      obtain ⟨g, i, hid, hi, hg, hn, I1, -⟩ := hP
      exact hplace { h with objects := o1, quota := q } _ id g i rfl rfl rfl rfl
        (fun _ _ x => Or.inl x) I1 hid hi hg hn (Or.inr ⟨rfl, rfl⟩) e
    | Err _ =>
      obtain ⟨I1, -⟩ := hP
      simp only at I1
      change (do
        let (_, o2, i1, n, q1) ← capabilities.core.sweep.sweep o1 h.tables.deref h.ipc h.notes
          h.waits.note.deref q
        let (r2, o3, q2) ← capabilities.core.make_steps.pick o2 q1 pid kind limit
        match r2 with
          | core.result.Result.Ok id =>
            capabilities.core.make.place
              { h with objects := o3, quota := q2, ipc := i1, notes := n } pid dst id kind
          | core.result.Result.Err _ =>
            ok (r2, { h with objects := o3, quota := q2, ipc := i1, notes := n })) = _ at e
      obtain ⟨⟨fr, o2, i1, n, q1⟩, hsw, e⟩ := bind_ok_inv e
      obtain ⟨I2, -, -, hi1⟩ := spec_of
        (NonosExtraction.CapObjects.sweep_inv o1 h.tables.deref h.ipc h.notes h.waits.note.deref q S I1)
        hsw
      simp only at I2 hi1
      obtain ⟨⟨r2, o3, q2⟩, hpk2, e⟩ := bind_ok_inv e
      have hP2 := spec_of (pick_fresh o2 q1 pid kind limit S I2 hp) hpk2
      cases r2 with
      | Ok id =>
        obtain ⟨g, i, hid, hi, hg, hn, I3, -⟩ := hP2
        exact hplace { h with objects := o3, quota := q2, ipc := i1, notes := n } _ id g i rfl rfl
          hi1 rfl (fun _ _ x => Or.inl x) I3 hid hi hg hn (Or.inr ⟨rfl, rfl⟩) e
      | Err _ =>
        obtain ⟨I3, -⟩ := hP2
        simp only [ok.injEq, Prod.mk.injEq] at e
        obtain ⟨rfl, rfl⟩ := e
        exact ⟨⟨rfl, rfl⟩, hi1, rfl, S, fun _ _ x => x, I3, hcr⟩

#print axioms make_refines

end NonosExtraction.CapCoreView
