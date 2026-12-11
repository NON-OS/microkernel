/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

IPC send and receive keep `IpcShape` on every outcome (`send_shape`,
`receive_shape`), on the extracted code of `src/capabilities/core/ipc/rule.rs`.
With `reply_shape`, and transfer, which writes no IPC state, every IPC call
keeps it; the state `Ipc::new` makes has it (`IpcFresh`, `ipcShape_fresh`),
and has no queued thread, so `QueuesNamed` and `SendersNamed` hold of it.
-/

import NonosExtraction.CapCoreIpcShapeRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem runB_lt {ipc : Ipc} {c : Std.U32} (h : runB ipc c = true) : c.val < ipc.th.length := by
  unfold runB at h
  cases e : ipc.th.val[c.val]? with
  | none => rw [e] at h; cases h
  | some _ => exact (List.getElem?_eq_some_iff.mp e).1

/-- **Send keeps `IpcShape`.** -/
theorem send_shape (t : Tables) (ipc : Ipc) (clock : Std.U64) (c h : Std.U32) (msg : Msg)
    (call : Bool) (S : IpcShape ipc) :
    capabilities.core.ipc.rule.send t ipc clock c h msg call ⦃ r => IpcShape r.2.1 ⦄ := by
  unfold capabilities.core.ipc.rule.send
  simp only [right_send, bind_tc_ok]
  step with endpoint_spec t ipc c h 1#u16
  rcases r with ke | er
  swap
  · simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from, S]
  obtain ⟨_, hrun, _, _, hq, _⟩ := r_post ke rfl
  have hc := runB_lt hrun
  unfold capabilities.core.ipc.rule.tick
  simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok, lift]
  rcases hn : U64.checked_add clock 1#u64 with _ | n
  · simp [core.option.Option.ok_or,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from, S]
  simp only [core.option.Option.ok_or, bind_tc_ok]
  step with spec_and (take_receiver_spec ipc ke.object S hq) (take_receiver_shape ipc ke.object S hq)
    as ⟨o, ipc1, hnone, hsome, S1⟩
  rcases o with _ | r2
  · have e1 := hnone rfl; rw [e1]
    step as ⟨x, f, hx, hf⟩
    have hS2 : IpcShape { ipc with th := f (.SendBlocked ke.object h ke.badge msg call) } := by
      rw [hf]; exact ipcShape_th S _ _
    step with push_shape _ ke.object c hS2 hq (by rw [hf]; simpa [alloc.vec.Vec.set] using hc)
      as ⟨ipc2, hS⟩
    exact hS
  · obtain ⟨hhead, _, hQ⟩ := hsome r2 rfl
    have hr : r2.val < ipc1.th.length := by rw [hQ.th]; exact S.heads _ _ hhead
    have hc1 : c.val < ipc1.th.length := by rw [hQ.th]; exact hc
    have b1 : (UScalar.cast .Usize r2).val < ipc1.inbox.length := by rw [cast_u32_usize, ← S1.inbox]; exact hr
    have b2 : (UScalar.cast .Usize r2).val < ipc1.th.length := by rw [cast_u32_usize]; exact hr
    have b4 : (UScalar.cast .Usize r2).val < ipc1.reply_to.length := by rw [cast_u32_usize, ← S1.reply]; exact hr
    step as ⟨x1, f1, hx1, hf1⟩
    step as ⟨x2, f2, hx2, hf2⟩
    have b3 : (UScalar.cast .Usize c).val < (f2 .Running).length := by
      rw [hf2, cast_u32_usize]; simpa [alloc.vec.Vec.set] using hc1
    split
    · step as ⟨x3, f3, hx3, hf3⟩
      step as ⟨x4, f4, hx4, hf4⟩
      rw [hf1, hf3, hf2, hf4]
      exact ipcShape_reply (ipcShape_inbox (ipcShape_th (ipcShape_th S1 _ _) _ _) _ _) _ _
        (fun q e => by cases e; simpa [alloc.vec.Vec.set] using hc1)
    · simp only [WP.spec_ok]
      rw [hf1, hf2]
      exact ipcShape_inbox (ipcShape_th S1 _ _) _ _

/-- **Receive keeps `IpcShape`.** -/
theorem receive_shape (t : Tables) (ipc : Ipc) (clock : Std.U64) (c h land : Std.U32)
    (S : IpcShape ipc) :
    capabilities.core.ipc.rule.receive t ipc clock c h land ⦃ r => IpcShape r.2.1 ⦄ := by
  unfold capabilities.core.ipc.rule.receive
  simp only [right_recv, bind_tc_ok]
  step with endpoint_spec t ipc c h 2#u16
  rcases r with ke | er
  swap
  · simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from, S]
  obtain ⟨_, hrun, _, _, hq, _⟩ := r_post ke rfl
  have hc := runB_lt hrun
  have hcr : (UScalar.cast .Usize c).val < ipc.reply_to.length := by
    rw [cast_u32_usize, ← S.reply]; exact hc
  simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok, lift, iu_eq _ _ hcr]
  split
  · simpa using S
  unfold capabilities.core.ipc.rule.tick
  simp only [bind_tc_ok, lift]
  rcases hn : U64.checked_add clock 1#u64 with _ | n
  · simp [core.option.Option.ok_or,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from, S]
  simp only [core.option.Option.ok_or, bind_tc_ok]
  step with spec_and (take_sender_spec ipc ke.object S hq) (take_sender_shape ipc ke.object S hq)
    as ⟨o, ipc1, hnone, hsome, S1⟩
  rcases o with _ | ⟨q, b, m, call⟩
  · have e1 := hnone rfl; rw [e1]
    step as ⟨x, f, hx, hf⟩
    have hS2 : IpcShape { ipc with th := f (.RecvBlocked ke.object h land) } := by
      rw [hf]; exact ipcShape_th S _ _
    step with push_shape _ ke.object c hS2 hq (by rw [hf]; simpa [alloc.vec.Vec.set] using hc)
      as ⟨ipc2, hS⟩
    exact hS
  · obtain ⟨hhead, _, hQ⟩ := hsome q b m call rfl
    have hr : q.val < ipc1.th.length := by rw [hQ.th]; exact S.heads _ _ hhead
    have hc1 : c.val < ipc1.th.length := by rw [hQ.th]; exact hc
    have b1 : (UScalar.cast .Usize c).val < ipc1.inbox.length := by rw [cast_u32_usize, ← S1.inbox]; exact hc1
    have b2 : (UScalar.cast .Usize q).val < ipc1.th.length := by rw [cast_u32_usize]; exact hr
    have b4 : (UScalar.cast .Usize c).val < ipc1.reply_to.length := by rw [cast_u32_usize, ← S1.reply]; exact hc1
    step as ⟨x1, f1, hx1, hf1⟩
    split
    · step as ⟨x2, f2, hx2, hf2⟩
      step as ⟨x3, f3, hx3, hf3⟩
      rw [hf1, hf2, hf3]
      exact ipcShape_reply (ipcShape_inbox (ipcShape_th S1 _ _) _ _) _ _
        (fun q' e => by cases e; simpa [alloc.vec.Vec.set] using hr)
    · step as ⟨x2, f2, hx2, hf2⟩
      rw [hf1, hf2]
      exact ipcShape_inbox (ipcShape_th S1 _ _) _ _

/-- The IPC state as `Ipc::new` makes it: every thread running and acting on
    its own table, no link, no queued thread, nothing delivered, no reply
    owed, the per-thread vectors of one length. -/
structure IpcFresh (ipc : Ipc) : Prop where
  space : ipc.th.length = ipc.space.length
  inbox : ipc.th.length = ipc.inbox.length
  reply : ipc.th.length = ipc.reply_to.length
  next : ipc.th.length = ipc.next.length
  links : ∀ l ∈ ipc.next.val, l = none
  queues : ∀ q ∈ ipc.queues.val, q.head = none ∧ q.tail = none
  owed : ∀ r ∈ ipc.reply_to.val, r = none

/-- **The fresh IPC state has the shape**, and no queue has a head, so
    `QueuesNamed` and `SendersNamed` hold of it whatever the tables. -/
theorem ipcShape_fresh {ipc : Ipc} (F : IpcFresh ipc) : IpcShape ipc where
  space := F.space
  inbox := F.inbox
  reply := F.reply
  qheads := fun i q e x h => by
    rw [(F.queues q (List.mem_of_getElem? e)).1] at h; cases h
  owed := fun p q h => by
    have := F.owed _ (List.mem_of_getElem? h); cases this
  next := F.next
  qtails := fun i q e x h => by
    rw [(F.queues q (List.mem_of_getElem? e)).2] at h; cases h
  links := fun p x h => by
    have := F.links _ (List.mem_of_getElem? h); cases this

theorem headV_fresh {ipc : Ipc} (F : IpcFresh ipc) (o : Std.U64) : headV ipc o = none := by
  unfold headV
  cases e : ipc.queues.val[(ixV o).val]? with
  | none => rfl
  | some q => simp only [Option.bind_some]; exact (F.queues q (List.mem_of_getElem? e)).1

theorem queuesNamed_fresh (t : Tables) {ipc : Ipc} (F : IpcFresh ipc) : QueuesNamed t ipc :=
  fun _ _ _ _ _ _ _ _ hh _ => by rw [headV_fresh F] at hh; cases hh

theorem sendersNamed_fresh (t : Tables) {ipc : Ipc} (F : IpcFresh ipc) : SendersNamed t ipc :=
  fun _ _ _ _ _ _ _ _ _ _ hh _ => by rw [headV_fresh F] at hh; cases hh

#print axioms send_shape
#print axioms receive_shape

end NonosExtraction.CapCoreView
