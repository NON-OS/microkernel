/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Notification signal and wait refine `Formal.Cap.Step.signal` and
`Step.wait`**, on the extracted code of `src/capabilities/core/ipc/notify.rs`.

The kernel keeps one word per object index (`Notes.word[ix o]`); the
specification one per object id (`notif o`). `NotesRel` relates them for
every object a live notification capability names, and `OneGen` says two
live notification capabilities with one index name one object. Under both,
each call is a forward simulation: the abstract state after it is the
specification post-state (`signalPost`, `waitPost`), and `NotesRel` holds
again. `wait` answers the word the specification takes.
-/

import NonosExtraction.CapCoreTransferInvRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

abbrev Notes := capabilities.core.ipc.notify.Notes

/-- The words of the specification are those of the kernel, for every live notification. -/
def NotesRel (t : Tables) (notes : Notes) (n : Formal.Cap.ObjRef → Nat) : Prop :=
  ∀ y (k : Cap), cell t y = some k → k.kind = capabilities.core.types.KIND_NOTIFICATION →
    ∀ (hi : (ixV k.object).val < notes.word.length),
      n k.object.val = (notes.word.val[(ixV k.object).val]'hi).val

/-- Two live notification capabilities with one index name one object. -/
def OneGen (t : Tables) : Prop :=
  ∀ y y' (k k' : Cap), cell t y = some k → cell t y' = some k' →
    k.kind = capabilities.core.types.KIND_NOTIFICATION →
    k'.kind = capabilities.core.types.KIND_NOTIFICATION →
    ixV k.object = ixV k'.object → k.object = k'.object

theorem right_signal : capabilities.core.ipc.notify.RIGHT_SIGNAL = ok 1#u16 := by
  unfold capabilities.core.ipc.notify.RIGHT_SIGNAL; rfl

theorem right_wait : capabilities.core.ipc.notify.RIGHT_WAIT = ok 2#u16 := by
  unfold capabilities.core.ipc.notify.RIGHT_WAIT; rfl

/-- **The notification behind a handle.** -/
theorem notification_spec (t : Tables) (ipc : Ipc) (notes : Notes) (c h : Std.U32)
    (right : Std.U16) :
    capabilities.core.ipc.notify.notification t ipc notes c h right ⦃ r => ∀ k, r = .Ok k →
      runB ipc c = true ∧ cell t ⟨spaceV ipc c, h⟩ = some k ∧
      k.kind = capabilities.core.types.KIND_NOTIFICATION ∧
      (ixV k.object).val < notes.word.length ∧ (k.rights &&& right) ≠ 0#u16 ⦄ := by
  unfold capabilities.core.ipc.notify.notification
  simp only [space_of_spec, live_spec, running_spec, handle_ok_spec, get_spec, ix_spec,
    bind_tc_ok, lift]
  split
  · split
    · rename_i hr
      split
      · cases hk : cell t ⟨spaceV ipc c, h⟩ with
        | none =>
          simp [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
            core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
            core.convert.FromSame.from]
        | some k =>
          simp only [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
            bind_tc_ok]
          split
          · simp
          · rename_i hkind
            split
            · simp
            · rename_i hq
              split
              · simp
              · rename_i hz
                simp only [WP.spec_ok]
                intro k' e; cases e
                refine ⟨hr, rfl, ?_, ?_, hz⟩
                · have := hkind; simp at this; exact UScalar.eq_of_val_eq this
                · have : ¬ notes.word.len ≤ ixV k.object := by simpa using hq
                  simp only [UScalar.le_equiv, not_le] at this
                  simpa using this
      · simp
    · simp
  · simp

/-- The base after a signal of `v` into object `o`. -/
def sigBase (base : Formal.Cap.St) (o v : Nat) : Formal.Cap.St :=
  { base with ipc := { base.ipc with
      notif := Formal.Cap.setF base.ipc.notif o (base.ipc.notif o ||| v) } }

/-- **Signal refines `Step.signal`.** -/
theorem signal_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (ipc : Ipc) (notes : Notes) (clock : Std.U64)
    (c h : Std.U32) (bits : Std.U64) (hsig : P.signalRight = 0) (hkd : KindsNamed kd)
    (S : IpcShape ipc) (R : NotesRel t notes base.ipc.notif) (G1 : OneGen t) :
    capabilities.core.ipc.notify.signal t ipc notes clock c h bits ⦃ r =>
      (r.1 = .Ok () → ∃ k : Cap, cell t ⟨spaceV ipc c, h⟩ = some k ∧
        Formal.Cap.Step P (absI kd base t ipc clock)
          (absI kd (sigBase base k.object.val (bits.val ||| k.badge.val)) t ipc r.2.2) ∧
        NotesRel t r.2.1 (sigBase base k.object.val (bits.val ||| k.badge.val)).ipc.notif) ∧
      (∀ e, r.1 = .Err e → r.2 = (notes, clock)) ⦄ := by
  unfold capabilities.core.ipc.notify.signal
  simp only [right_signal, bind_tc_ok]
  step with notification_spec t ipc notes c h 1#u16
  rcases r with k | er
  swap
  · simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  obtain ⟨hrun, hk, hkind, hq, hsr⟩ := r_post k rfl
  unfold capabilities.core.ipc.rule.tick
  simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok, lift]
  rcases hn : U64.checked_add clock 1#u64 with _ | n
  · simp [core.option.Option.ok_or,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  simp only [core.option.Option.ok_or, bind_tc_ok, ix_spec]
  step as ⟨x, f, hx, hf⟩
  refine ⟨fun _ => ⟨k, hk, ?_, ?_⟩, fun e h => by cases h⟩
  · have R2 := ipcRel_abs base.ipc t.length S
    have hc := runB_lt hrun
    have hthc : (absI kd base t ipc clock).ipc.th c.val = .running := R2.run c hrun
    have hsp : (absI kd base t ipc clock).ipc.space c.val = (spaceV ipc c).val :=
      R2.space c (by rw [← S.space]; exact hc) (lt_of_cell hk)
    have hlook : (absI kd base t ipc clock).lookup
        ⟨(absI kd base t ipc clock).ipc.space c.val, h.val⟩ = some (absCap kd k) := by
      rw [hsp]; have := lookup_abs_slot kd { base with ipc := ipcAbs base.ipc ipc t.length } t clock
        ⟨spaceV ipc c, h⟩
      rw [hk] at this; exact this
    have hkd' : (absCap kd k).kind = .notification := by simp only [absCap]; rw [hkind]; exact hkd.2
    have hs : Formal.has (absCap kd k).rights P.signalRight = true := by
      rw [hsig]; exact testBit_of_and (m := 1#u16) (by rfl) hsr
    have e : absI kd (sigBase base k.object.val (bits.val ||| k.badge.val)) t ipc n =
        Formal.Cap.signalPost (absI kd base t ipc clock) (absCap kd k).obj
          (bits.val ||| (absCap kd k).badge) := by
      unfold absI abs sigBase Formal.Cap.signalPost Formal.Cap.St.tick ipcAbs
      simp only [checked_add_some hn, absCap]
    rw [e]
    exact Formal.Cap.Step.signal _ c.val h.val _ (bits.val) hthc hlook hkd' hs
  · intro y k' hk' hkind' hi'
    have hl : (f (x ||| (bits ||| k.badge))).val =
        notes.word.val.set (ixV k.object).val (x ||| (bits ||| k.badge)) := by
      rw [hf]; rfl
    have hi2 : (ixV k'.object).val < notes.word.length := by
      have := hi'; change (ixV k'.object).val < (f _).val.length at this
      rw [hl] at this; simpa using this
    have hw : (f (x ||| (bits ||| k.badge))).val[(ixV k'.object).val]? =
        if (ixV k'.object).val = (ixV k.object).val then some (x ||| (bits ||| k.badge))
        else notes.word.val[(ixV k'.object).val]? := by
      rw [hl, getElem?_set_nat _ _ _ _ hq]
    have hget : ∀ (l : List Std.U64) (j : Nat) (hj : j < l.length) (v : Std.U64),
        l[j]? = some v → l[j]'hj = v := fun l j hj v e => by
      rw [List.getElem?_eq_getElem hj] at e; simpa using e
    unfold sigBase Formal.Cap.setF
    simp only
    by_cases he : k'.object = k.object
    · have hix : ixV k'.object = ixV k.object := by rw [he]
      simp only [he, if_true, hl, List.getElem_set]
      rw [R _ k hk hkind hq, UScalar.val_or, UScalar.val_or, hx]
    · have hv : k'.object.val ≠ k.object.val := fun e => he (UScalar.eq_of_val_eq e)
      have hix : (ixV k'.object).val ≠ (ixV k.object).val := fun e =>
        he (G1 _ _ k' k hk' hk hkind' hkind (UScalar.eq_of_val_eq e))
      rw [if_neg hv, R y k' hk' hkind' hi2]
      rw [if_neg hix, List.getElem?_eq_getElem hi2] at hw
      exact congrArg (·.val) (hget _ _ hi' _ hw).symm

/-- The base after thread `c` waits on object `o`. -/
def waitBase (base : Formal.Cap.St) (c o : Nat) : Formal.Cap.St :=
  { base with ipc := { base.ipc with
      got := Formal.Cap.setF base.ipc.got c (some (base.ipc.notif o)),
      notif := Formal.Cap.setF base.ipc.notif o 0 } }

/-- **Wait refines `Step.wait`**, and answers the word the specification takes. -/
theorem wait_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (ipc : Ipc) (notes : Notes) (clock : Std.U64)
    (c h : Std.U32) (hwait : P.waitRight = 1) (hkd : KindsNamed kd)
    (S : IpcShape ipc) (R : NotesRel t notes base.ipc.notif) (G1 : OneGen t) :
    capabilities.core.ipc.notify.wait t ipc notes clock c h ⦃ r =>
      (∀ w, r.1 = .Ok w → ∃ k : Cap, cell t ⟨spaceV ipc c, h⟩ = some k ∧
        w.val = base.ipc.notif k.object.val ∧
        Formal.Cap.Step P (absI kd base t ipc clock)
          (absI kd (waitBase base c.val k.object.val) t ipc r.2.2) ∧
        NotesRel t r.2.1 (waitBase base c.val k.object.val).ipc.notif) ∧
      (∀ e, r.1 = .Err e → r.2 = (notes, clock)) ⦄ := by
  unfold capabilities.core.ipc.notify.wait
  simp only [right_wait, bind_tc_ok]
  step with notification_spec t ipc notes c h 2#u16
  rcases r with k | er
  swap
  · simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  obtain ⟨hrun, hk, hkind, hq, hsr⟩ := r_post k rfl
  unfold capabilities.core.ipc.rule.tick
  simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok, lift]
  rcases hn : U64.checked_add clock 1#u64 with _ | n
  · simp [core.option.Option.ok_or,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  simp only [core.option.Option.ok_or, bind_tc_ok, ix_spec, iu_eq _ _ hq]
  step as ⟨x, f, hx, hf⟩
  refine ⟨fun w hw => ⟨k, hk, ?_, ?_, ?_⟩, fun e h => by cases h⟩
  · simp only at hw; cases hw; rw [R _ k hk hkind hq]
  · have R2 := ipcRel_abs base.ipc t.length S
    have hc := runB_lt hrun
    have hthc : (absI kd base t ipc clock).ipc.th c.val = .running := R2.run c hrun
    have hsp : (absI kd base t ipc clock).ipc.space c.val = (spaceV ipc c).val :=
      R2.space c (by rw [← S.space]; exact hc) (lt_of_cell hk)
    have hlook : (absI kd base t ipc clock).lookup
        ⟨(absI kd base t ipc clock).ipc.space c.val, h.val⟩ = some (absCap kd k) := by
      rw [hsp]; have := lookup_abs_slot kd { base with ipc := ipcAbs base.ipc ipc t.length } t clock
        ⟨spaceV ipc c, h⟩
      rw [hk] at this; exact this
    have hkd' : (absCap kd k).kind = .notification := by simp only [absCap]; rw [hkind]; exact hkd.2
    have hs : Formal.has (absCap kd k).rights P.waitRight = true := by
      rw [hwait]; exact testBit_of_and (m := 2#u16) (by rfl) hsr
    have e : absI kd (waitBase base c.val k.object.val) t ipc n =
        Formal.Cap.waitPost (absI kd base t ipc clock) c.val (absCap kd k).obj := by
      unfold absI abs waitBase Formal.Cap.waitPost Formal.Cap.St.tick ipcAbs
      simp only [checked_add_some hn, absCap]
    rw [e]
    exact Formal.Cap.Step.wait _ c.val h.val _ hthc hlook hkd' hs
  · intro y k' hk' hkind' hi'
    have hl : (f 0#u64).val = notes.word.val.set (ixV k.object).val 0#u64 := by rw [hf]; rfl
    have hi2 : (ixV k'.object).val < notes.word.length := by
      have := hi'; change (ixV k'.object).val < (f _).val.length at this
      rw [hl] at this; simpa using this
    unfold waitBase Formal.Cap.setF
    simp only
    by_cases he : k'.object = k.object
    · simp only [he, if_true, hl, List.getElem_set]; rfl
    · have hv : k'.object.val ≠ k.object.val := fun e => he (UScalar.eq_of_val_eq e)
      have hix : (ixV k'.object).val ≠ (ixV k.object).val := fun e =>
        he (G1 _ _ k' k hk' hk hkind' hkind (UScalar.eq_of_val_eq e))
      rw [if_neg hv, R y k' hk' hkind' hi2]
      simp only [hl, List.getElem_set, Ne.symm hix, if_false]

#print axioms signal_refines
#print axioms wait_refines

end NonosExtraction.CapCoreView
