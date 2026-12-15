/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**What `core::make` guarantees** (F-6, F-7). `MakePost`: an `Ok id` is
one `.create` step of the specification from the state `make` started
in, a refusal keeps the tables and the clock, only the queues of the IPC
state change, and `ObjInv` holds for the pairs handed out before and at
most one more, with `Created` of the base after it (`madeBase`).
`place_post`: a placement of a pair not handed out, from a state that
agrees with the start on what the abstraction reads, meets it, given
`Created base S` (`MakeCreatedRefinement.lean`).
-/

import NonosExtraction.MakePlaceRefinement
import NonosExtraction.PickFreshRefinement
import NonosExtraction.CapCoreAbandonRefinement
import NonosExtraction.MakeCreatedRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
open NonosExtraction.ObjList (idOf)

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The specification state with the IPC abstraction of `h` fixed in. -/
def baseOf (base : Formal.Cap.St) (h : capabilities.core.life.Held) : Formal.Cap.St :=
  { base with ipc := ipcAbs base.ipc h.ipc (tabs h).length }

/-- The base after `make` answers `res`: an `Ok id` records the object. -/
def madeBase (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h : capabilities.core.life.Held) (pid : Std.U32) (kind : Std.U8)
    (res : core.result.Result Std.U64 capabilities.core.make.MakeError) : Formal.Cap.St :=
  match res with
  | .Ok id => createBase (baseOf base h) pid.val id.val (kd kind) ((rightsV kind).getD 0#u16).val
  | .Err _ => base

/-- A kind `make` gives rights to is one of the two IPC kinds. -/
theorem ipc_of_rights {kd : Std.U8 → Formal.Cap.Kind} {kind : Std.U8} {r : Std.U16}
    (hkd : KindsNamed kd) (hr : rightsV kind = some r) : IpcKind (kd kind) := by
  obtain ⟨he, hn⟩ := hkd
  unfold capabilities.core.types.KIND_ENDPOINT at he
  unfold capabilities.core.types.KIND_NOTIFICATION at hn
  unfold rightsV at hr
  split at hr
  · rename_i h3; subst h3; exact Or.inl he
  · split at hr
    · rename_i h4; subst h4; exact Or.inr hn
    · cases hr

/-- What `make` guarantees of its answer `res` and the state `h'` it leaves:
    an `Ok id` is one `.create` step of the specification from the state of
    `h`, a refusal keeps the tables and the clock; of the IPC state only
    the queues change, the wait records do not, and `ObjInv` holds for the
    pairs handed out before and at most one more, with `Created` of the
    base after it. -/
def MakePost (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h : capabilities.core.life.Held) (pid : Std.U32) (kind : Std.U8) (dst : Std.U32)
    (S : Nat → Nat → Prop) (res : core.result.Result Std.U64 capabilities.core.make.MakeError)
    (h' : capabilities.core.life.Held) : Prop :=
  (match res with
    | .Ok id => ∃ rights, rightsV kind = some rights ∧
        Formal.Cap.StepAs P (absI kd base (tabs h) h.ipc h.clock)
          (abs kd (createBase (baseOf base h) pid.val id.val (kd kind) rights.val)
            (tabs h') h'.clock)
          (.create pid.val id.val (kd kind) rights.val dst.val)
    | .Err _ => tabs h' = tabs h ∧ h'.clock = h.clock) ∧
  { h'.ipc with queues := h.ipc.queues } = h.ipc ∧ h'.waits = h.waits ∧
  ∃ S' : Nat → Nat → Prop, (∀ g i, S g i → S' g i) ∧ ObjInv h'.objects S' ∧
    Created (madeBase kd base h pid kind res) S'

theorem place_post (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h : capabilities.core.life.Held) (pid dst : Std.U32) (kind : Std.U8)
    (S : Nat → Nat → Prop) (res : core.result.Result Std.U64 capabilities.core.make.MakeError)
    (h' : capabilities.core.life.Held) (hslots : P.slots = 4096)
    (hrow : ∀ T ∈ (tabs h).val, T.slots.length ≤ 4096) (hkd : KindsNamed kd)
    (hcls : ∀ o, P.classOf o (kd kind) = 3)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m,
      (absI kd base (tabs h) h.ipc h.clock).maskOf pid.val = some m →
      base.made pid.val < P.limitOf m)
    (hcr : Created base S) :
    ∀ (h0 : capabilities.core.life.Held) (S0 : Nat → Nat → Prop) (id : Std.U64)
      (g i : Nat), tabs h0 = tabs h → h0.clock = h.clock →
      { h0.ipc with queues := h.ipc.queues } = h.ipc → h0.waits = h.waits →
      (∀ g i, S g i → S0 g i) → ObjInv h0.objects S0 →
      id.val = idOf g i → i < 65536 → g < 2 ^ 48 → ¬ S g i → S0 g i →
      capabilities.core.make.place h0 pid dst id kind = ok (res, h') →
      MakePost P kd base h pid kind dst S res h' := by
  intro h0 S0 id g i ht hc hi hw hS I0 hid hlt hg hn hS0 ep
  have hA : absI kd base (tabs h) h.ipc h.clock = abs kd (baseOf base h) (tabs h) h.clock := rfl
  have hfresh : (baseOf base h).created id.val = none := fresh_of_created hcr hid hlt hg hn
  have hq := spec_of (place_as P kd (baseOf base h) h0 pid dst id kind S0 hslots
    (by rw [ht]; exact hrow) hkd hfresh (hcls _) (by rw [ht, hc, ← hA]; exact hacts)
    (by rw [ht, hc, ← hA]; exact hroom) I0) ep
  obtain ⟨hm, I', hip, hwt⟩ := hq
  refine ⟨?_, ?_, by rw [hwt, hw], S0, hS, I', ?_⟩
  · cases res with
    | Ok x =>
      obtain ⟨rfl, rights, hr, hst⟩ := hm
      exact ⟨rights, hr, by rw [hA, ← ht, ← hc]; exact hst⟩
    | Err _ => obtain ⟨h1, h2⟩ := hm; exact ⟨h1.trans ht, h2.trans hc⟩
  · rw [← hi]
    have := congrArg (fun x : capabilities.core.ipc.types.Ipc =>
      ({ x with queues := h.ipc.queues } : capabilities.core.ipc.types.Ipc)) hip
    simpa using this
  · cases res with
    | Ok x =>
      obtain ⟨rfl, rights, hr, -⟩ := hm
      simp only [madeBase, hr, Option.getD_some]
      exact created_create (base := baseOf base h) (created_mono hcr hS) (ipc_of_rights hkd hr)
        hid hlt hS0
    | Err _ => exact created_mono hcr hS

#print axioms place_post

end NonosExtraction.CapCoreView
