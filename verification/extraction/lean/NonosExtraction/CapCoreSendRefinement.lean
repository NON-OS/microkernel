/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**IPC send refines `Formal.Cap.Step.send` or `Step.sendBlock`**, on the
extracted code of `send` in `src/capabilities/core/ipc/rule.rs`. A send that
finds a receiver at the head of the queue of the endpoint delivers to it
(`send`); one that finds none blocks the caller (`sendBlock`); one refused
changes neither the IPC state nor the clock. Premises: `IpcShape`,
`QueuesNamed`, Send at bit 0 and the endpoint kind named.
-/

import NonosExtraction.CapCoreIpcQueueRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The whole abstract state after IPC writes and a clock tick. -/
theorem absI_tick (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables)
    (ipc ipc' : Ipc) (clock n : Std.U64) (hn : n.val = clock.val + 1) :
    absI kd base t ipc' n =
      { absI kd base t ipc clock with ipc := ipcAbs base.ipc ipc' t.length }.tick := by
  unfold absI abs Formal.Cap.St.tick; simp only [hn]

theorem ipcAbs_th (b : Formal.Cap.Ipc) (ipc : Ipc) (m : Nat) (i : Std.Usize) (x : TSt)
    (hi : i.val < ipc.th.length) :
    ipcAbs b { ipc with th := ipc.th.set i x } m =
      { ipcAbs b ipc m with th := Formal.Cap.setF (ipcAbs b ipc m).th i.val (tAbs x) } := by
  unfold ipcAbs; simp only [alloc.vec.Vec.set]; congr 1; funext p
  unfold Formal.Cap.setF; rw [getElem?_set_nat _ _ _ _ hi]; by_cases hp : p = i.val <;> simp [hp]

theorem ipcAbs_inbox (b : Formal.Cap.Ipc) (ipc : Ipc) (m : Nat) (i : Std.Usize)
    (x : Option capabilities.core.ipc.types.Delivered) (hi : i.val < ipc.inbox.length) :
    ipcAbs b { ipc with inbox := ipc.inbox.set i x } m =
      { ipcAbs b ipc m with inbox := Formal.Cap.setF (ipcAbs b ipc m).inbox i.val (x.map dAbs) } := by
  unfold ipcAbs; simp only [alloc.vec.Vec.set]; congr 1; funext p
  unfold Formal.Cap.setF; rw [getElem?_set_nat _ _ _ _ hi]; by_cases hp : p = i.val <;> simp [hp]

theorem ipcAbs_reply (b : Formal.Cap.Ipc) (ipc : Ipc) (m : Nat) (i : Std.Usize) (x : Option Std.U32)
    (hi : i.val < ipc.reply_to.length) :
    ipcAbs b { ipc with reply_to := ipc.reply_to.set i x } m =
      { ipcAbs b ipc m with replyTo := Formal.Cap.setF (ipcAbs b ipc m).replyTo i.val (x.map (·.val)) } := by
  unfold ipcAbs; simp only [alloc.vec.Vec.set]; congr 1; funext p
  unfold Formal.Cap.setF; rw [getElem?_set_nat _ _ _ _ hi]; by_cases hp : p = i.val <;> simp [hp]

theorem setF_self {α β : Type} [DecidableEq α] (f : α → β) (a : α) :
    Formal.Cap.setF f a (f a) = f := by
  funext x; unfold Formal.Cap.setF; by_cases hx : x = a <;> simp [hx]

/-- Writing the state of one thread keeps `IpcShape`. -/
theorem ipcShape_th {ipc : Ipc} (S : IpcShape ipc) (i : Std.Usize) (x : TSt) :
    IpcShape { ipc with th := ipc.th.set i x } where
  space := by simpa [alloc.vec.Vec.set] using S.space
  inbox := by simpa [alloc.vec.Vec.set] using S.inbox
  reply := by simpa [alloc.vec.Vec.set] using S.reply
  qheads := fun i q h => by simpa [alloc.vec.Vec.set] using S.qheads i q h
  owed := fun p q h => by simpa [alloc.vec.Vec.set] using S.owed p q h
  next := by simpa [alloc.vec.Vec.set] using S.next
  qtails := fun i q h => by simpa [alloc.vec.Vec.set] using S.qtails i q h
  links := fun p y h => by simpa [alloc.vec.Vec.set] using S.links p y h

theorem send_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (ipc : Ipc) (clock : Std.U64) (c h : Std.U32) (msg : Msg)
    (call : Bool) (hsend : P.sendRight = 0) (hkd : KindsNamed kd) (S : IpcShape ipc)
    (Q : QueuesNamed t ipc) :
    capabilities.core.ipc.rule.send t ipc clock c h msg call ⦃ r =>
      (∀ x, r.1 = .Ok x → Formal.Cap.Step P (absI kd base t ipc clock) (absI kd base t r.2.1 r.2.2)) ∧
      (∀ e, r.1 = .Err e → r.2 = (ipc, clock)) ⦄ := by
  unfold capabilities.core.ipc.rule.send
  simp only [right_send, bind_tc_ok]
  step with endpoint_spec t ipc c h 1#u16
  rcases r with ke | er
  swap
  · simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  obtain ⟨hlive, hrun, hke, hkind, hq, hsr⟩ := r_post ke rfl
  unfold capabilities.core.ipc.rule.tick
  simp only [bind_tc_ok, lift]
  rcases hn : U64.checked_add clock 1#u64 with _ | n
  · simp [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  simp only [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok]
  have hc : c.val < ipc.th.length := by
    unfold runB at hrun
    cases e : ipc.th.val[c.val]? with
    | none => rw [e] at hrun; cases hrun
    | some _ => exact (List.getElem?_eq_some_iff.mp e).1
  have hc' : (UScalar.cast .Usize c).val < ipc.th.length := by rw [cast_u32_usize]; exact hc
  have R := ipcRel_abs base.ipc t.length S
  have hthc : (absI kd base t ipc clock).ipc.th c.val = .running := R.run c hrun
  have hsp : (absI kd base t ipc clock).ipc.space c.val = (spaceV ipc c).val :=
    R.space c (by rw [← S.space]; exact hc) (lt_of_cell hke)
  have hlook : (absI kd base t ipc clock).lookup
      ⟨(absI kd base t ipc clock).ipc.space c.val, h.val⟩ = some (absCap kd ke) := by
    rw [hsp]; have := lookup_abs_slot kd { base with ipc := ipcAbs base.ipc ipc t.length } t clock
      ⟨spaceV ipc c, h⟩
    rw [hke] at this; exact this
  have hkd' : (absCap kd ke).kind = .endpoint := by simp only [absCap]; rw [hkind]; exact hkd.1
  have hs : Formal.has (absCap kd ke).rights P.sendRight = true := by
    rw [hsend]; exact testBit_of_and (m := 1#u16) (by rfl) hsr
  have hn' := checked_add_some hn
  step with take_receiver_spec ipc ke.object S hq as ⟨o, ipc1, hnone, hsome⟩
  rcases o with _ | r2
  · have e1 := hnone rfl; rw [e1]
    step as ⟨x, f, hx, hf⟩
    have hS2 : IpcShape { ipc with th := f (.SendBlocked ke.object h ke.badge msg call) } := by
      rw [hf]; exact ipcShape_th S _ _
    step with push_spec _ ke.object c hS2 hq
      (by rw [hf]; simpa [alloc.vec.Vec.set] using hc) as ⟨ipc2, hQ⟩
    refine ⟨fun _ _ => ?_, fun e h => by cases h⟩
    have e : absI kd base t ipc2 n = Formal.Cap.sendBlockPost (absI kd base t ipc clock) c.val
        (absCap kd ke).obj h.val (absCap kd ke).badge (msgAbs msg) call := by
      rw [absI_tick _ _ _ ipc _ clock n hn', qonly_abs _ hQ, hf, ipcAbs_th _ _ _ _ _ hc']
      simp only [cast_u32_usize]; rfl
    rw [e]
    exact Formal.Cap.Step.sendBlock _ c.val h.val _ (msgAbs msg) call hthc hlook hkd' hs
  · obtain ⟨hhead, ⟨e', h', l', hthr⟩, hQ⟩ := hsome r2 rfl
    have hr : r2.val < ipc.th.length := S.heads _ _ hhead
    have hr' : (UScalar.cast .Usize r2).val < ipc.th.length := by rw [cast_u32_usize]; exact hr
    have he' : e' = ke.object := Q _ ke r2 e' h' l' hke hkind hhead hthr
    have hthr' : (absI kd base t ipc clock).ipc.th r2.val = .recvBlocked (absCap kd ke).obj h'.val := by
      have := R.recv r2 e' h' l' hthr; rw [he'] at this; exact this
    rw [hQ.inbox, hQ.th, hQ.reply]
    step as ⟨x1, f1, hx1, hf1⟩
    · rw [← S.inbox]; exact hr'
    step as ⟨x2, f2, hx2, hf2⟩
    have hsend_post : ∀ m cl X, X = Formal.Cap.deliverPost (absI kd base t ipc clock) c.val r2.val
        (absCap kd ke).badge m cl → Formal.Cap.Step P (absI kd base t ipc clock) X := by
      intro m cl X hX; rw [hX]
      exact Formal.Cap.Step.send _ c.val h.val _ r2.val h'.val m cl hthc hlook hkd' hs hthr'
    split
    · rename_i hcall
      step as ⟨x3, f3, hx3, hf3⟩
      · rw [hf2]; simpa [alloc.vec.Vec.set] using hc'
      step as ⟨x4, f4, hx4, hf4⟩
      · rw [← S.reply]; exact hr'
      refine ⟨fun _ _ => ?_, fun e h => by cases h⟩
      apply hsend_post (msgAbs msg) call
      rw [absI_tick _ _ _ ipc _ clock n hn', hf1, hf3, hf2, hf4, hcall]
      unfold Formal.Cap.deliverPost
      simp only [if_true]
      congr 2
      rw [absI_ipc]
      unfold ipcAbs
      simp only [alloc.vec.Vec.set, cast_u32_usize, hQ.space]
      have hcr : c.val < ipc.reply_to.length := by rw [← S.reply]; exact hc
      have hri : r2.val < ipc.inbox.length := by rw [← S.inbox]; exact hr
      have hrr : r2.val < ipc.reply_to.length := by rw [← S.reply]; exact hr
      congr 1
      · funext p
        unfold Formal.Cap.setF
        rw [getElem?_set_nat _ _ _ _ (by simpa using hc), getElem?_set_nat _ _ _ _ hr]
        by_cases hpc : p = c.val
        · subst hpc; simp [tAbs]
        · by_cases hpr : p = r2.val
          · subst hpr; simp [hpc, tAbs]
          · simp [hpc, hpr]
      · funext p
        unfold Formal.Cap.setF
        rw [getElem?_set_nat _ _ _ _ hri]
        by_cases hpr : p = r2.val <;> simp [hpr, dAbs, absCap]
      · funext p
        unfold Formal.Cap.setF
        rw [getElem?_set_nat _ _ _ _ hrr]
        by_cases hpr : p = r2.val <;> simp [hpr]
    · rename_i hcall
      simp only [Bool.not_eq_true] at hcall
      simp only [WP.spec_ok]
      refine ⟨fun _ _ => ?_, fun e h => by cases h⟩
      apply hsend_post (msgAbs msg) call
      rw [absI_tick _ _ _ ipc _ clock n hn', hf1, hf2, hcall]
      unfold Formal.Cap.deliverPost
      simp only [Bool.false_eq_true, if_false]
      congr 2
      rw [absI_ipc]
      unfold ipcAbs
      simp only [alloc.vec.Vec.set, cast_u32_usize, hQ.space]
      have hri : r2.val < ipc.inbox.length := by rw [← S.inbox]; exact hr
      have hcth : ipc.th.val[c.val]? = some .Running := by
        unfold runB at hrun; split at hrun
        · assumption
        · cases hrun
      congr 1
      · funext p
        unfold Formal.Cap.setF
        rw [getElem?_set_nat _ _ _ _ hr]
        by_cases hpc : p = c.val
        · subst hpc
          by_cases hpr : c.val = r2.val
          · simp [hpr, tAbs]
          · simp [hpr, hcth, tAbs]
        · by_cases hpr : p = r2.val
          · subst hpr; simp [hpc, tAbs]
          · simp [hpc, hpr]
      · funext p
        unfold Formal.Cap.setF
        rw [getElem?_set_nat _ _ _ _ hri]
        by_cases hpr : p = r2.val <;> simp [hpr, dAbs, absCap]


#print axioms send_refines

end NonosExtraction.CapCoreView
