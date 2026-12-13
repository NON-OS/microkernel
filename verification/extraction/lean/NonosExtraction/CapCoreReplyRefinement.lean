/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**IPC reply refines `Formal.Cap.Step.reply`**, labelled `.reply`, on the extracted code of
`src/capabilities/core/ipc/reply.rs`. A reply that answers `Ok q` moves the
specification by its `reply` step: the reply of the caller right is spent, the
waiting thread `q` runs with the message delivered (badge 0), the clock
ticks. One that answers `Err` changes neither the IPC state nor the clock.
The only premise is `IpcShape`.
-/

import NonosExtraction.CapCoreIpcAbsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem getElem?_set_nat {α : Type} (l : List α) (i : Nat) (x : α) (p : Nat)
    (hi : i < l.length) : (l.set i x)[p]? = if p = i then some x else l[p]? := by
  by_cases h : p = i
  · subst h; simp [hi]
  · simp [h, List.getElem?_set_ne (Ne.symm h)]

theorem imu_eq {α : Type} (v : alloc.vec.Vec α) (i : Std.Usize) (h : i.val < v.length) :
    ∃ x, v.index_mut_usize i = ok (x, v.set i) := by
  unfold alloc.vec.Vec.index_mut_usize
  obtain ⟨x, hx, _⟩ := WP.spec_imp_exists (alloc.vec.Vec.index_usize_spec v i h)
  exact ⟨x, by rw [hx]⟩

theorem reply_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (ipc : Ipc) (clock : Std.U64) (c : Std.U32) (msg : Msg)
    (S : IpcShape ipc) :
    capabilities.core.ipc.reply.reply ipc clock c msg ⦃ r =>
      (∀ q, r.1 = .Ok q → Formal.Cap.StepAs P (absI kd base t ipc clock) (absI kd base t r.2.1 r.2.2)
        (.reply c.val (msgAbs msg))) ∧
      (∀ e, r.1 = .Err e → r.2 = (ipc, clock)) ⦄ := by
  unfold capabilities.core.ipc.reply.reply
  rw [running_spec]; simp only [bind_tc_ok, lift]
  split
  swap
  · simp
  rename_i hrun
  have hc : c.val < ipc.th.length := by
    unfold runB at hrun
    cases e : ipc.th.val[c.val]? with
    | none => rw [e] at hrun; cases hrun
    | some _ => exact (List.getElem?_eq_some_iff.mp e).1
  have hcr : c.val < ipc.reply_to.length := by rw [← S.reply]; exact hc
  simp only [alloc.vec.Vec.index_slice_index]
  obtain ⟨o, hox, hov⟩ := WP.spec_imp_exists (alloc.vec.Vec.index_usize_spec ipc.reply_to
    (UScalar.cast .Usize c) (by rw [cast_u32_usize]; exact hcr))
  rw [hox]; simp only [bind_tc_ok]
  have hrep : ipc.reply_to.val[c.val]? = some o := by
    rw [List.getElem?_eq_getElem hcr, hov]; simp
  rcases o with _ | q
  · simp
  have hq : q.val < ipc.th.length := S.owed c.val q hrep
  unfold capabilities.core.ipc.rule.tick
  simp only [lift, bind_tc_ok]
  rcases hn : U64.checked_add clock 1#u64 with _ | n
  · simp [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  simp only [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok,
    alloc.vec.Vec.index_mut_slice_index]
  have hqi : (UScalar.cast .Usize q).val < ipc.inbox.length := by rw [cast_u32_usize, ← S.inbox]; exact hq
  have hqt : (UScalar.cast .Usize q).val < ipc.th.length := by rw [cast_u32_usize]; exact hq
  have hcr' : (UScalar.cast .Usize c).val < ipc.reply_to.length := by rw [cast_u32_usize]; exact hcr
  obtain ⟨x1, e1⟩ := imu_eq _ _ hqi
  obtain ⟨x2, e2⟩ := imu_eq _ _ hqt
  obtain ⟨x3, e3⟩ := imu_eq _ _ hcr'
  rw [e1, e2, e3]; simp only [bind_tc_ok]
  refine ⟨fun _ _ => ?_, fun e h => by cases h⟩
  have hth : (absI kd base t ipc clock).ipc.th c.val = .running := by
    rw [absI_ipc]; exact (ipcRel_abs base.ipc _ S).run c hrun
  have hto : (absI kd base t ipc clock).ipc.replyTo c.val = some q.val := by
    rw [absI_ipc]; simp only [ipcAbs, hrep]; rfl
  have e : absI kd base t { ipc with
      th := ipc.th.set (UScalar.cast .Usize q) .Running,
      inbox := ipc.inbox.set (UScalar.cast .Usize q) (some { «from» := c, badge := 0#u64, msg := msg }),
      reply_to := ipc.reply_to.set (UScalar.cast .Usize c) none } n =
      Formal.Cap.replyPost (absI kd base t ipc clock) c.val q.val (msgAbs msg) := by
    have hn' := checked_add_some hn
    unfold absI abs Formal.Cap.replyPost Formal.Cap.St.tick
    simp only [hn']
    congr 1
    simp only [ipcAbs, alloc.vec.Vec.set, cast_u32_usize]
    congr 1
    · funext p
      rw [getElem?_set_nat _ _ _ _ hq]
      unfold Formal.Cap.setF
      by_cases hp : p = q.val <;> simp [hp, tAbs]
    · funext p
      rw [getElem?_set_nat _ _ _ _ (by have := hqi; rw [cast_u32_usize] at this; exact this)]
      unfold Formal.Cap.setF
      by_cases hp : p = q.val <;> simp [hp, dAbs]
    · funext p
      rw [getElem?_set_nat _ _ _ _ hcr]
      unfold Formal.Cap.setF
      by_cases hp : p = c.val <;> simp [hp]
  rw [e]
  exact ⟨_, Formal.Cap.Does.reply (a1 := hth) (a2 := hto)⟩

#print axioms reply_refines

end NonosExtraction.CapCoreView
