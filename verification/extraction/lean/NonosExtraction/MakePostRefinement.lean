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
most one more. `place_post`: a placement of a pair not handed out, from
a state that agrees with the start on what the abstraction reads, meets
it, given that `base` records as created only ids at pairs handed out.
-/

import NonosExtraction.MakePlaceRefinement
import NonosExtraction.PickFreshRefinement
import NonosExtraction.CapCoreAbandonRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
open NonosExtraction.ObjList (idOf idOf_inj)

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The specification state with the IPC abstraction of `h` fixed in. -/
def baseOf (base : Formal.Cap.St) (h : capabilities.core.life.Held) : Formal.Cap.St :=
  { base with ipc := ipcAbs base.ipc h.ipc (tabs h).length }

/-- What `make` guarantees of its answer `res` and the state `h'` it leaves:
    an `Ok id` is one `.create` step of the specification from the state of
    `h`, a refusal keeps the tables and the clock; of the IPC state only
    the queues change, the wait records do not, and `ObjInv` holds for the
    pairs handed out before and at most one more. -/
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
  ∃ S' : Nat → Nat → Prop, (∀ g i, S g i → S' g i) ∧ ObjInv h'.objects S'

/-- An id `pick` hands out at a pair outside `S` is not one `base` records
    as created, when `base` records only ids of pairs in `S`. -/
theorem fresh_of_cr {base : Formal.Cap.St} {h : capabilities.core.life.Held}
    {S : Nat → Nat → Prop} {id : Std.U64} {g i : Nat}
    (hcr : ∀ o, base.created o ≠ none → ∃ g i, o = idOf g i ∧ i < 65536 ∧ S g i)
    (hid : id.val = idOf g i) (hlt : i < 65536) (hn : ¬ S g i) :
    (baseOf base h).created id.val = none := by
  by_contra hne
  obtain ⟨g', i', e', hi', hS'⟩ := hcr id.val hne
  obtain ⟨rfl, rfl⟩ := idOf_inj hlt hi' (hid.symm.trans e')
  exact hn hS'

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
    (hcr : ∀ o, base.created o ≠ none → ∃ g i, o = idOf g i ∧ i < 65536 ∧ S g i) :
    ∀ (h0 : capabilities.core.life.Held) (S0 : Nat → Nat → Prop) (id : Std.U64)
      (g i : Nat), tabs h0 = tabs h → h0.clock = h.clock →
      { h0.ipc with queues := h.ipc.queues } = h.ipc → h0.waits = h.waits →
      (∀ g i, S g i → S0 g i) → ObjInv h0.objects S0 →
      id.val = idOf g i → i < 65536 → ¬ S g i →
      capabilities.core.make.place h0 pid dst id kind = ok (res, h') →
      MakePost P kd base h pid kind dst S res h' := by
  intro h0 S0 id g i ht hc hi hw hS I0 hid hlt hn ep
  have hA : absI kd base (tabs h) h.ipc h.clock = abs kd (baseOf base h) (tabs h) h.clock := rfl
  have hfresh : (baseOf base h).created id.val = none := fresh_of_cr hcr hid hlt hn
  have hq := spec_of (place_as P kd (baseOf base h) h0 pid dst id kind S0 hslots
    (by rw [ht]; exact hrow) hkd hfresh (hcls _) (by rw [ht, hc, ← hA]; exact hacts)
    (by rw [ht, hc, ← hA]; exact hroom) I0) ep
  obtain ⟨hm, I', hip, hwt⟩ := hq
  refine ⟨?_, ?_, by rw [hwt, hw], S0, hS, I'⟩
  · cases res with
    | Ok x =>
      obtain ⟨rfl, rights, hr, hst⟩ := hm
      exact ⟨rights, hr, by rw [hA, ← ht, ← hc]; exact hst⟩
    | Err _ => obtain ⟨h1, h2⟩ := hm; exact ⟨h1.trans ht, h2.trans hc⟩
  · rw [← hi]
    have := congrArg (fun x : capabilities.core.ipc.types.Ipc =>
      ({ x with queues := h.ipc.queues } : capabilities.core.ipc.types.Ipc)) hip
    simpa using this

#print axioms place_post

end NonosExtraction.CapCoreView
