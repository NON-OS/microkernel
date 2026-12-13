/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**IPC send refines `Formal.Cap.Step.send` or `Step.sendBlock`**, labelled (`SendAs`), on the
extracted code of `send` in `src/capabilities/core/ipc/rule.rs`. A send that
finds a receiver at the head of the queue of the endpoint delivers to it
(`send`); one that finds none blocks the caller (`sendBlock`); one refused
changes neither the IPC state nor the clock. Premises: `IpcShape`,
`QueuesNamed`, Send at bit 0 and the endpoint kind named.
-/

import NonosExtraction.CapCoreIpcWriteRefinement
import NonosExtraction.CapCoreIpcAsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem send_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (ipc : Ipc) (clock : Std.U64) (c h : Std.U32) (msg : Msg)
    (call : Bool) (hsend : P.sendRight = 0) (hkd : KindsNamed kd) (S : IpcShape ipc)
    (Q : QueuesNamed t ipc) :
    capabilities.core.ipc.rule.send t ipc clock c h msg call ⦃ r =>
      (∀ x, r.1 = .Ok x → SendAs P (absI kd base t ipc clock) (absI kd base t r.2.1 r.2.2)
        c.val h.val (msgAbs msg) call) ∧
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
    exact Or.inl ⟨_, Formal.Cap.Does.sendBlock (a1 := hthc) (a2 := hlook) (a3 := hkd') (a4 := hs)⟩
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
        (absCap kd ke).badge m cl → SendAs P (absI kd base t ipc clock) X c.val h.val m cl := by
      intro m cl X hX; rw [hX]
      exact Or.inr ⟨r2.val, _, Formal.Cap.Does.send (a1 := hthc) (a2 := hlook) (a3 := hkd') (a4 := hs)
        (a5 := hthr')⟩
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
