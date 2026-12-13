/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**IPC receive refines `Formal.Cap.Step.recv` or `Step.recvBlock`**, labelled (`RecvAs`), on the
extracted code of `receive` in `src/capabilities/core/ipc/rule.rs`. A receive
that finds a sender at the head of the queue of the endpoint takes its message
and badge, and on a call holds the reply right (`recv`); one that finds none
blocks the caller (`recvBlock`); one refused, a caller that owes a reply
among them, changes neither the IPC state nor the clock. Premises:
`IpcShape`, `SendersNamed`, Receive at bit 1 and the endpoint kind named.
-/

import NonosExtraction.CapCoreSendRefinement
import NonosExtraction.CapCoreIpcRightsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The sender at the head of the queue of an endpoint is blocked on it. -/
def SendersNamed (t : Tables) (ipc : Ipc) : Prop :=
  ∀ y (k : Cap) x e h b m call, cell t y = some k → k.kind = capabilities.core.types.KIND_ENDPOINT →
    headV ipc k.object = some x → ipc.th.val[x.val]? = some (.SendBlocked e h b m call) →
    e = k.object

theorem receive_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (ipc : Ipc) (clock : Std.U64) (c h land : Std.U32)
    (hrecv : P.recvRight = 1) (hkd : KindsNamed kd) (S : IpcShape ipc)
    (Q : SendersNamed t ipc) :
    capabilities.core.ipc.rule.receive t ipc clock c h land ⦃ r =>
      (∀ x, r.1 = .Ok x → RecvAs P (absI kd base t ipc clock) (absI kd base t r.2.1 r.2.2)
        c.val h.val) ∧
      (∀ e, r.1 = .Err e → r.2 = (ipc, clock)) ⦄ := by
  unfold capabilities.core.ipc.rule.receive
  simp only [right_recv, bind_tc_ok]
  step with endpoint_spec t ipc c h 2#u16
  rcases r with ke | er
  swap
  · simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  obtain ⟨hlive, hrun, hke, hkind, hq, hsr⟩ := r_post ke rfl
  have hc : c.val < ipc.th.length := by
    unfold runB at hrun
    cases e : ipc.th.val[c.val]? with
    | none => rw [e] at hrun; cases hrun
    | some _ => exact (List.getElem?_eq_some_iff.mp e).1
  have hc' : (UScalar.cast .Usize c).val < ipc.th.length := by rw [cast_u32_usize]; exact hc
  have hcr : (UScalar.cast .Usize c).val < ipc.reply_to.length := by rw [← S.reply]; exact hc'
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
  have hs : Formal.has (absCap kd ke).rights P.recvRight = true := by
    rw [hrecv]; exact testBit_of_and (m := 2#u16) (by rfl) hsr
  simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok, lift,
    iu_eq _ _ hcr]
  split
  · simp
  rename_i howe
  have hnone : (absI kd base t ipc clock).ipc.replyTo c.val = none := by
    rw [absI_ipc]; simp only [ipcAbs]
    have hcr2 : c.val < ipc.reply_to.val.length := by have := hcr; rw [cast_u32_usize] at this; exact this
    rw [List.getElem?_eq_getElem hcr2]
    simp only [cast_u32_usize] at howe
    cases e : ipc.reply_to.val[c.val]'hcr2 with
    | none => rfl
    | some _ => simp [e] at howe
  unfold capabilities.core.ipc.rule.tick
  simp only [bind_tc_ok, lift]
  rcases hn : U64.checked_add clock 1#u64 with _ | n
  · simp [core.option.Option.ok_or,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  simp only [core.option.Option.ok_or, bind_tc_ok]
  have hn' := checked_add_some hn
  step with take_sender_spec ipc ke.object S hq as ⟨o, ipc1, hno, hso⟩
  rcases o with _ | ⟨q, b, m, call⟩
  · have e1 := hno rfl; rw [e1]
    step as ⟨x, f, hx, hf⟩
    have hS2 : IpcShape { ipc with th := f (.RecvBlocked ke.object h land) } := by
      rw [hf]; exact ipcShape_th S _ _
    step with push_spec _ ke.object c hS2 hq
      (by rw [hf]; simpa [alloc.vec.Vec.set] using hc) as ⟨ipc2, hQ⟩
    refine ⟨fun _ _ => ?_, fun e h => by cases h⟩
    have e : absI kd base t ipc2 n = Formal.Cap.recvBlockPost (absI kd base t ipc clock) c.val
        (absCap kd ke).obj h.val := by
      rw [absI_tick _ _ _ ipc _ clock n hn', qonly_abs _ hQ, hf, ipcAbs_th _ _ _ _ _ hc']
      simp only [cast_u32_usize]; rfl
    rw [e]
    exact Or.inl ⟨_, Formal.Cap.Does.recvBlock (a1 := hthc) (a2 := hlook) (a3 := hkd') (a4 := hs)
      (a5 := hnone)⟩
  · obtain ⟨hhead, ⟨e', h', hthq⟩, hQ⟩ := hso q b m call rfl
    have hq' : q.val < ipc.th.length := S.heads _ _ hhead
    have hqc : (UScalar.cast .Usize q).val < ipc.th.length := by rw [cast_u32_usize]; exact hq'
    have he' : e' = ke.object := Q _ ke q e' h' b m call hke hkind hhead hthq
    have hthq' : (absI kd base t ipc clock).ipc.th q.val =
        .sendBlocked (absCap kd ke).obj h'.val b.val (msgAbs m) call := by
      rw [absI_ipc]; simp only [ipcAbs]; rw [hthq, he']; rfl
    have hpost : ∀ X, X = Formal.Cap.takePost (absI kd base t ipc clock) c.val q.val b.val
        (msgAbs m) call → RecvAs P (absI kd base t ipc clock) X c.val h.val := by
      intro X hX; rw [hX]
      exact Or.inr ⟨q.val, _, Formal.Cap.Does.recv (a1 := hthc) (a2 := hlook) (a3 := hkd') (a4 := hs)
        (a5 := hnone) (a6 := hthq')⟩
    have hci : c.val < ipc.inbox.length := by rw [← S.inbox]; exact hc
    have hcr' : c.val < ipc.reply_to.length := by rw [← S.reply]; exact hc
    rw [hQ.inbox, hQ.th, hQ.reply]
    step as ⟨x1, f1, hx1, hf1⟩
    split
    · rename_i hcall
      step as ⟨x2, f2, hx2, hf2⟩
      step as ⟨x3, f3, hx3, hf3⟩
      refine ⟨fun _ _ => ?_, fun e h => by cases h⟩
      apply hpost
      rw [absI_tick _ _ _ ipc _ clock n hn', hf1, hf2, hf3, hcall]
      unfold Formal.Cap.takePost
      simp only [if_true]
      congr 2
      rw [absI_ipc]
      unfold ipcAbs
      simp only [alloc.vec.Vec.set, cast_u32_usize, hQ.space]
      congr 1
      · funext p
        unfold Formal.Cap.setF
        rw [getElem?_set_nat _ _ _ _ hq']
        by_cases hp : p = q.val <;> simp [hp, tAbs]
      · funext p
        unfold Formal.Cap.setF
        rw [getElem?_set_nat _ _ _ _ hci]
        by_cases hp : p = c.val <;> simp [hp, dAbs]
      · funext p
        unfold Formal.Cap.setF
        rw [getElem?_set_nat _ _ _ _ hcr']
        by_cases hp : p = c.val <;> simp [hp]
    · rename_i hcall
      simp only [Bool.not_eq_true] at hcall
      step as ⟨x2, f2, hx2, hf2⟩
      refine ⟨fun _ _ => ?_, fun e h => by cases h⟩
      apply hpost
      rw [absI_tick _ _ _ ipc _ clock n hn', hf1, hf2, hcall]
      unfold Formal.Cap.takePost
      simp only [Bool.false_eq_true, if_false]
      congr 2
      rw [absI_ipc]
      unfold ipcAbs
      simp only [alloc.vec.Vec.set, cast_u32_usize, hQ.space]
      congr 1
      · funext p
        unfold Formal.Cap.setF
        rw [getElem?_set_nat _ _ _ _ hq']
        by_cases hp : p = q.val <;> simp [hp, tAbs]
      · funext p
        unfold Formal.Cap.setF
        rw [getElem?_set_nat _ _ _ _ hci]
        by_cases hp : p = c.val <;> simp [hp, dAbs]

#print axioms receive_refines

end NonosExtraction.CapCoreView
