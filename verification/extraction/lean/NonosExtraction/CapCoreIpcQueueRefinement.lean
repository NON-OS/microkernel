/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The endpoint queues of `src/capabilities/core/ipc/meet.rs` on the extracted
code: `pop`, `push`, `take_receiver` and `take_sender` change only the queue
links (`next`, `queues`), which the specification does not have, and leave
every thread state, table, delivery and reply right as they were (`QOnly`).
A take answers the thread at the head of the queue, blocked as the take asks.
-/

import NonosExtraction.CapCoreReplyRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- `ipc'` differs from `ipc` in its queue links only. -/
structure QOnly (ipc ipc' : Ipc) : Prop where
  th : ipc'.th = ipc.th
  space : ipc'.space = ipc.space
  inbox : ipc'.inbox = ipc.inbox
  reply : ipc'.reply_to = ipc.reply_to
  next : ipc'.next.length = ipc.next.length
  queues : ipc'.queues.length = ipc.queues.length

theorem qonly_abs (b : Formal.Cap.Ipc) {ipc ipc' : Ipc} (h : QOnly ipc ipc') :
    ipcAbs b ipc' = ipcAbs b ipc := by
  unfold ipcAbs; rw [h.th, h.space, h.inbox, h.reply]

theorem iu_eq {α : Type} (v : alloc.vec.Vec α) (i : Std.Usize) (h : i.val < v.length) :
    alloc.vec.Vec.index_usize v i = ok (v.val[i.val]'h) := by
  obtain ⟨x, hx, hv⟩ := WP.spec_imp_exists (alloc.vec.Vec.index_usize_spec v i h)
  rw [hx, hv]

theorem imu_eq' {α : Type} (v : alloc.vec.Vec α) (i : Std.Usize) (h : i.val < v.length) :
    v.index_mut_usize i = ok (v.val[i.val]'h, v.set i) := by
  unfold alloc.vec.Vec.index_mut_usize; rw [iu_eq v i h]

theorem pop_spec (ipc : Ipc) (o : Std.U64) (h : Std.U32) (hq : (ixV o).val < ipc.queues.length)
    (hh : headV ipc o = some h) (hn : h.val < ipc.next.length) :
    capabilities.core.ipc.meet.pop ipc o ⦃ x ipc' => x = h ∧ QOnly ipc ipc' ⦄ := by
  unfold capabilities.core.ipc.meet.pop
  have hqe : (ipc.queues.val[(ixV o).val]'hq).head = some h := by
    unfold headV at hh; rw [List.getElem?_eq_getElem hq] at hh; simpa using hh
  have hn' : (UScalar.cast .Usize h).val < ipc.next.length := by rw [cast_u32_usize]; exact hn
  simp only [ix_spec, bind_tc_ok, alloc.vec.Vec.index_slice_index,
    alloc.vec.Vec.index_mut_slice_index, iu_eq _ _ hq, hqe, lift,
    core.option.Option.unwrap_or, iu_eq _ _ hn']
  step as ⟨x1, f1, hx1, hf1⟩
  step as ⟨x2, f2, hx2, hf2⟩
  split
  · step as ⟨x3, f3, hx3, hf3⟩
    · rw [hf2]; simpa [alloc.vec.Vec.set] using hq
    · refine ⟨rfl, rfl, rfl, rfl, ?_, ?_⟩
      · rw [hf1]; simp [alloc.vec.Vec.set]
      · rw [hf3, hf2]; simp [alloc.vec.Vec.set]
  · simp only [WP.spec_ok]
    refine ⟨rfl, rfl, rfl, rfl, rfl, ?_, ?_⟩
    · rw [hf1]; simp [alloc.vec.Vec.set]
    · rw [hf2]; simp [alloc.vec.Vec.set]

theorem headV_eq {ipc : Ipc} {o : Std.U64} (hq : (ixV o).val < ipc.queues.length) :
    headV ipc o = (ipc.queues.val[(ixV o).val]'hq).head := by
  unfold headV; rw [List.getElem?_eq_getElem hq]; rfl

/-- **`take_receiver`**: none and nothing changed, or the head of the queue,
    blocked in a receive, taken off it with only the queue links changed. -/
theorem take_receiver_spec (ipc : Ipc) (o : Std.U64) (S : IpcShape ipc)
    (hq : (ixV o).val < ipc.queues.length) :
    capabilities.core.ipc.meet.take_receiver ipc o ⦃ r ipc' =>
      (r = none → ipc' = ipc) ∧
      (∀ x, r = some x → headV ipc o = some x ∧
        (∃ e h l, ipc.th.val[x.val]? = some (.RecvBlocked e h l)) ∧ QOnly ipc ipc') ⦄ := by
  unfold capabilities.core.ipc.meet.take_receiver
  simp only [ix_spec, bind_tc_ok, alloc.vec.Vec.index_slice_index, iu_eq _ _ hq,
    core.option.Option.Insts.CoreOpsTry_traitTry.branch]
  have hh := headV_eq hq
  cases e : (ipc.queues.val[(ixV o).val]'hq).head with
  | none =>
    simp [core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual]
  | some r =>
    rw [e] at hh
    have hr : r.val < ipc.th.length := S.heads o r hh
    have hr' : (UScalar.cast .Usize r).val < ipc.th.length := by rw [cast_u32_usize]; exact hr
    simp only [lift, bind_tc_ok, iu_eq _ _ hr']
    have hth : ipc.th.val[r.val]? = some (ipc.th.val[(UScalar.cast .Usize r).val]'hr') := by
      rw [List.getElem?_eq_getElem hr]; simp
    cases ex : ipc.th.val[(UScalar.cast .Usize r).val]'hr' with
    | RecvBlocked e' h' l' =>
      simp only
      split
      · step with pop_spec ipc o r hq hh (by rw [← S.next]; exact hr) as ⟨x, ipc', hx, hQ⟩
        refine ⟨(fun h => by cases h), fun y hy => ?_⟩
        cases hy; subst hx
        exact ⟨hh, ⟨e', h', l', by rw [hth, ex]⟩, hQ⟩
      · simp
    | _ => simp

/-- **`take_sender`**: none and nothing changed, or the head of the queue,
    blocked in a send with this badge, message and call flag, taken off it
    with only the queue links changed. -/
theorem take_sender_spec (ipc : Ipc) (o : Std.U64) (S : IpcShape ipc)
    (hq : (ixV o).val < ipc.queues.length) :
    capabilities.core.ipc.meet.take_sender ipc o ⦃ r ipc' =>
      (r = none → ipc' = ipc) ∧
      (∀ x b m call, r = some (x, b, m, call) → headV ipc o = some x ∧
        (∃ e h, ipc.th.val[x.val]? = some (.SendBlocked e h b m call)) ∧ QOnly ipc ipc') ⦄ := by
  unfold capabilities.core.ipc.meet.take_sender
  simp only [ix_spec, bind_tc_ok, alloc.vec.Vec.index_slice_index, iu_eq _ _ hq,
    core.option.Option.Insts.CoreOpsTry_traitTry.branch]
  have hh := headV_eq hq
  cases e : (ipc.queues.val[(ixV o).val]'hq).head with
  | none =>
    simp [core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual]
  | some r =>
    rw [e] at hh
    have hr : r.val < ipc.th.length := S.heads o r hh
    have hr' : (UScalar.cast .Usize r).val < ipc.th.length := by rw [cast_u32_usize]; exact hr
    simp only [lift, bind_tc_ok, iu_eq _ _ hr']
    have hth : ipc.th.val[r.val]? = some (ipc.th.val[(UScalar.cast .Usize r).val]'hr') := by
      rw [List.getElem?_eq_getElem hr]; simp
    cases ex : ipc.th.val[(UScalar.cast .Usize r).val]'hr' with
    | SendBlocked e' h' b' m' c' =>
      simp only
      split
      · step with pop_spec ipc o r hq hh (by rw [← S.next]; exact hr) as ⟨x, ipc', hx, hQ⟩
        refine ⟨(fun h => by cases h), fun y b m call hy => ?_⟩
        cases hy; subst hx
        exact ⟨hh, ⟨e', h', by rw [hth, ex]⟩, hQ⟩
      · simp
    | _ => simp

/-- **`push`** changes only the queue links. -/
theorem push_spec (ipc : Ipc) (o : Std.U64) (p : Std.U32) (S : IpcShape ipc)
    (hq : (ixV o).val < ipc.queues.length) (hp : p.val < ipc.th.length) :
    capabilities.core.ipc.meet.push ipc o p ⦃ ipc' => QOnly ipc ipc' ⦄ := by
  unfold capabilities.core.ipc.meet.push
  have hp' : (UScalar.cast .Usize p).val < ipc.next.length := by rw [cast_u32_usize, ← S.next]; exact hp
  simp only [lift, bind_tc_ok, alloc.vec.Vec.index_mut_slice_index, ix_spec]
  step as ⟨x1, f1, hx1, hf1⟩
  step as ⟨x2, f2, hx2, hf2⟩
  have htl : ∀ t, x2.tail = some t → t.val < ipc.next.length := by
    intro t ht; rw [← S.next]; apply S.tails o t
    rw [List.getElem?_eq_getElem hq]; simp only [Option.bind_some]; rw [← ht, hx2]
  cases ht : x2.tail with
  | none =>
    simp only [bind_tc_ok]
    step as ⟨x3, f3, hx3, hf3⟩
    · rw [hf2]; simpa [alloc.vec.Vec.set] using hq
    · refine ⟨rfl, rfl, rfl, rfl, ?_, ?_⟩
      · rw [hf1]; simp [alloc.vec.Vec.set]
      · rw [hf3, hf2]; simp [alloc.vec.Vec.set]
  | some t =>
    have ht' : (UScalar.cast .Usize t).val < (f1 none).length := by
      rw [cast_u32_usize, hf1]; simpa [alloc.vec.Vec.set] using htl t ht
    simp only [bind_assoc_eq]
    step as ⟨f4, hx4, hf4⟩
    rcases f4 with ⟨y4, g4⟩
    step as ⟨x3, f3, hx3, hf3⟩
    · rw [hf2]; simpa [alloc.vec.Vec.set] using hq
    · refine ⟨rfl, rfl, rfl, rfl, ?_, ?_⟩
      · simp only at hf4; rw [hf4, hf1]; simp [alloc.vec.Vec.set]
      · rw [hf3, hf2]; simp [alloc.vec.Vec.set]

end NonosExtraction.CapCoreView
