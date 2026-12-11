/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`IpcShape` is kept by the endpoint queue operations of
`src/capabilities/core/ipc/meet.rs`: `pop`, `push` and both takes leave every
per-thread vector its length, and every queue head, tail and link they write
names a thread (`pop_shape`, `push_shape`, `take_receiver_shape`,
`take_sender_shape`). `shape_of` reduces each to the queues and links the
operation writes. Reply keeps it too (`reply_shape`).
-/

import NonosExtraction.CapCoreReceiveRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

abbrev Queue := capabilities.core.ipc.types.Queue

/-- Every queue head and tail names a thread. -/
def QueuesIn (ipc : Ipc) (n : Nat) : Prop :=
  ∀ (i : Nat) (q : Queue), ipc.queues.val[i]? = some q →
    (∀ x, q.head = some x → x.val < n) ∧ (∀ x, q.tail = some x → x.val < n)

/-- **A change to the queue links alone keeps `IpcShape`** when the new
    queues and links name threads. -/
theorem shape_of {ipc ipc' : Ipc} (S : IpcShape ipc) (Q : QOnly ipc ipc')
    (hq : QueuesIn ipc' ipc.th.length)
    (hn : ∀ (p : Nat) (x : Std.U32), ipc'.next.val[p]? = some (some x) → x.val < ipc.th.length) :
    IpcShape ipc' where
  space := by rw [Q.th, Q.space]; exact S.space
  inbox := by rw [Q.th, Q.inbox]; exact S.inbox
  reply := by rw [Q.th, Q.reply]; exact S.reply
  qheads := fun i q e x h => by rw [Q.th]; exact (hq i q e).1 x h
  owed := fun p x h => by rw [Q.th]; rw [Q.reply] at h; exact S.owed p x h
  next := by rw [Q.th, Q.next]; exact S.next
  qtails := fun i q e x h => by rw [Q.th]; exact (hq i q e).2 x h
  links := fun p x h => by rw [Q.th]; exact hn p x h

theorem queuesIn_set {ipc : Ipc} {n : Nat} (hq : QueuesIn ipc n) (qs : alloc.vec.Vec Queue)
    (i : Nat) (v : Queue) (hl : i < qs.length) (hqs : ∀ j q, qs.val[j]? = some q → j ≠ i →
      ipc.queues.val[j]? = some q)
    (hv : (∀ x, v.head = some x → x.val < n) ∧ (∀ x, v.tail = some x → x.val < n))
    (ipc' : Ipc) (he : ipc'.queues.val = qs.val.set i v) : QueuesIn ipc' n := by
  intro j q hj
  rw [he, getElem?_set_nat _ _ _ _ hl] at hj
  by_cases h : j = i
  · rw [if_pos h] at hj; cases hj; exact hv
  · rw [if_neg h] at hj; exact hq j q (hqs j q hj h)

theorem pop_shape (ipc : Ipc) (o : Std.U64) (h : Std.U32) (S : IpcShape ipc)
    (hq : (ixV o).val < ipc.queues.length) (hh : headV ipc o = some h) :
    capabilities.core.ipc.meet.pop ipc o ⦃ _ ipc' => IpcShape ipc' ⦄ := by
  have hn : h.val < ipc.next.length := by rw [← S.next]; exact S.heads o h hh
  have hqe : (ipc.queues.val[(ixV o).val]'hq).head = some h := by
    unfold headV at hh; rw [List.getElem?_eq_getElem hq] at hh; simpa using hh
  have hn' : (UScalar.cast .Usize h).val < ipc.next.length := by rw [cast_u32_usize]; exact hn
  have HQ : QueuesIn ipc ipc.th.length := fun i q e => ⟨S.qheads i q e, S.qtails i q e⟩
  have hnx : ∀ y, ipc.next.val[h.val] = some y → y.val < ipc.th.length := fun y e =>
    S.links h.val y (by rw [List.getElem?_eq_getElem hn, e])
  unfold capabilities.core.ipc.meet.pop
  simp only [ix_spec, bind_tc_ok, alloc.vec.Vec.index_slice_index,
    alloc.vec.Vec.index_mut_slice_index, iu_eq _ _ hq, hqe, lift,
    core.option.Option.unwrap_or, iu_eq _ _ hn']
  step as ⟨x1, f1, hx1, hf1⟩
  step as ⟨x2, f2, hx2, hf2⟩
  have hlinks : ∀ (p : Nat) (x : Std.U32), (f1 none).val[p]? = some (some x) → x.val < ipc.th.length := by
    intro p x hp
    rw [hf1] at hp; simp only [alloc.vec.Vec.set, cast_u32_usize] at hp
    rw [getElem?_set_nat _ _ _ _ hn] at hp
    split at hp
    · cases hp
    · exact S.links p x hp
  split
  · step as ⟨x3, f3, hx3, hf3⟩
    · rw [hf2]; simpa [alloc.vec.Vec.set] using hq
    · refine shape_of S ⟨rfl, rfl, rfl, rfl, ?_, ?_⟩ ?_ hlinks
      · rw [hf1]; simp [alloc.vec.Vec.set]
      · rw [hf3, hf2]; simp [alloc.vec.Vec.set]
      · have hl2 : (ixV o).val < (f2 { x2 with head := ipc.next.val[(UScalar.cast .Usize h).val] }).length := by
          rw [hf2]; simpa [alloc.vec.Vec.set] using hq
        refine queuesIn_set HQ _ (ixV o).val _ hl2 (fun j q hj hji => ?_) ⟨?_, ?_⟩ _ (by rw [hf3]; rfl)
        · rw [hf2] at hj; simp only [alloc.vec.Vec.set] at hj
          rwa [getElem?_set_nat _ _ _ _ hq, if_neg hji] at hj
        · intro y hy
          have e3 : x3.head = ipc.next.val[(UScalar.cast .Usize h).val] := by
            subst hf2; rw [hx3]; simp [alloc.vec.Vec.set]
          simp only at hy; rw [e3] at hy
          exact hnx y (by simpa using hy)
        · intro y hy; cases hy
  · simp only [WP.spec_ok, WP.uncurry']
    refine shape_of S ⟨rfl, rfl, rfl, rfl, ?_, ?_⟩ ?_ hlinks
    · rw [hf1]; simp [alloc.vec.Vec.set]
    · rw [hf2]; simp [alloc.vec.Vec.set]
    · refine queuesIn_set HQ ipc.queues (ixV o).val _ hq (fun j q hj _ => hj) ⟨?_, ?_⟩ _ (by rw [hf2]; rfl)
      · intro y hy; exact hnx y (by simpa using hy)
      · intro y hy
        exact S.qtails _ x2 (by rw [hx2, List.getElem?_eq_getElem hq]) y hy

theorem take_receiver_shape (ipc : Ipc) (o : Std.U64) (S : IpcShape ipc)
    (hq : (ixV o).val < ipc.queues.length) :
    capabilities.core.ipc.meet.take_receiver ipc o ⦃ _ ipc' => IpcShape ipc' ⦄ := by
  unfold capabilities.core.ipc.meet.take_receiver
  simp only [ix_spec, bind_tc_ok, alloc.vec.Vec.index_slice_index, iu_eq _ _ hq,
    core.option.Option.Insts.CoreOpsTry_traitTry.branch]
  have hh := headV_eq hq
  cases e : (ipc.queues.val[(ixV o).val]'hq).head with
  | none =>
    simp [core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual, S]
  | some r =>
    rw [e] at hh
    have hr' : (UScalar.cast .Usize r).val < ipc.th.length := by
      rw [cast_u32_usize]; exact S.heads o r hh
    simp only [lift, bind_tc_ok, iu_eq _ _ hr']
    cases ex : ipc.th.val[(UScalar.cast .Usize r).val]'hr' with
    | RecvBlocked e' h' l' =>
      simp only
      split
      · step with pop_shape ipc o r S hq hh as ⟨x, ipc', hS⟩
        exact hS
      · simp [S]
    | _ => simp [S]

theorem take_sender_shape (ipc : Ipc) (o : Std.U64) (S : IpcShape ipc)
    (hq : (ixV o).val < ipc.queues.length) :
    capabilities.core.ipc.meet.take_sender ipc o ⦃ _ ipc' => IpcShape ipc' ⦄ := by
  unfold capabilities.core.ipc.meet.take_sender
  simp only [ix_spec, bind_tc_ok, alloc.vec.Vec.index_slice_index, iu_eq _ _ hq,
    core.option.Option.Insts.CoreOpsTry_traitTry.branch]
  have hh := headV_eq hq
  cases e : (ipc.queues.val[(ixV o).val]'hq).head with
  | none =>
    simp [core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual, S]
  | some r =>
    rw [e] at hh
    have hr' : (UScalar.cast .Usize r).val < ipc.th.length := by
      rw [cast_u32_usize]; exact S.heads o r hh
    simp only [lift, bind_tc_ok, iu_eq _ _ hr']
    cases ex : ipc.th.val[(UScalar.cast .Usize r).val]'hr' with
    | SendBlocked e' h' b' m' c' =>
      simp only
      split
      · step with pop_shape ipc o r S hq hh as ⟨x, ipc', hS⟩
        exact hS
      · simp [S]
    | _ => simp [S]

theorem push_shape (ipc : Ipc) (o : Std.U64) (p : Std.U32) (S : IpcShape ipc)
    (hq : (ixV o).val < ipc.queues.length) (hp : p.val < ipc.th.length) :
    capabilities.core.ipc.meet.push ipc o p ⦃ ipc' => IpcShape ipc' ⦄ := by
  unfold capabilities.core.ipc.meet.push
  have hpn : p.val < ipc.next.length := by rw [← S.next]; exact hp
  have HQ : QueuesIn ipc ipc.th.length := fun i q e => ⟨S.qheads i q e, S.qtails i q e⟩
  simp only [lift, bind_tc_ok, alloc.vec.Vec.index_mut_slice_index, ix_spec]
  step as ⟨x1, f1, hx1, hf1⟩
  step as ⟨x2, f2, hx2, hf2⟩
  have hx2q : ipc.queues.val[(ixV o).val]? = some x2 := by rw [hx2, List.getElem?_eq_getElem hq]
  have hl1 : ∀ (j : Nat) (x : Std.U32), (f1 none).val[j]? = some (some x) → x.val < ipc.th.length := by
    intro j x hj
    rw [hf1] at hj; simp only [alloc.vec.Vec.set, cast_u32_usize] at hj
    rw [getElem?_set_nat _ _ _ _ hpn] at hj
    split at hj
    · cases hj
    · exact S.links j x hj
  have hl2 : (ixV o).val < (f2 { head := none, tail := none }).length := by
    rw [hf2]; simpa [alloc.vec.Vec.set] using hq
  cases ht : x2.tail with
  | none =>
    simp only [bind_tc_ok]
    step as ⟨x3, f3, hx3, hf3⟩
    · rw [hf2]; simpa [alloc.vec.Vec.set] using hq
    · refine shape_of S ⟨rfl, rfl, rfl, rfl, ?_, ?_⟩ ?_ hl1
      · rw [hf1]; simp [alloc.vec.Vec.set]
      · rw [hf3, hf2]; simp [alloc.vec.Vec.set]
      · have hl3 : (ixV o).val < (f2 { head := some p, tail := none }).length := by
          rw [hf2]; simpa [alloc.vec.Vec.set] using hq
        have e3 : x3.head = some p := by subst hf2; rw [hx3]; simp [alloc.vec.Vec.set]
        refine queuesIn_set HQ _ (ixV o).val _ hl3 (fun j q hj hji => ?_) ⟨?_, ?_⟩ _ (by rw [hf3]; rfl)
        · rw [hf2] at hj; simp only [alloc.vec.Vec.set] at hj
          rwa [getElem?_set_nat _ _ _ _ hq, if_neg hji] at hj
        · intro y hy; simp only at hy; rw [e3] at hy; cases hy; exact hp
        · intro y hy; cases hy; exact hp
  | some t =>
    have htl : t.val < ipc.th.length := S.qtails _ x2 hx2q t ht
    have ht' : (UScalar.cast .Usize t).val < (f1 none).length := by
      have : t.val < ipc.next.length := by rw [← S.next]; exact htl
      rw [cast_u32_usize, hf1]; simpa [alloc.vec.Vec.set] using this
    simp only [bind_assoc_eq]
    step as ⟨f4, hx4, hf4⟩
    rcases f4 with ⟨y4, g4⟩
    step as ⟨x3, f3, hx3, hf3⟩
    · rw [hf2]; simpa [alloc.vec.Vec.set] using hq
    · refine shape_of S ⟨rfl, rfl, rfl, rfl, ?_, ?_⟩ ?_ ?_
      · simp only at hf4; rw [hf4, hf1]; simp [alloc.vec.Vec.set]
      · rw [hf3, hf2]; simp [alloc.vec.Vec.set]
      · have hl3 : (ixV o).val < (f2 { head := x2.head, tail := some t }).length := by
          rw [hf2]; simpa [alloc.vec.Vec.set] using hq
        have e3 : x3.head = x2.head := by subst hf2; rw [hx3]; simp [alloc.vec.Vec.set]
        refine queuesIn_set HQ _ (ixV o).val _ hl3 (fun j q hj hji => ?_) ⟨?_, ?_⟩ _ (by rw [hf3]; rfl)
        · rw [hf2] at hj; simp only [alloc.vec.Vec.set] at hj
          rwa [getElem?_set_nat _ _ _ _ hq, if_neg hji] at hj
        · intro y hy; simp only at hy; rw [e3] at hy; exact S.qheads _ x2 hx2q y hy
        · intro y hy; cases hy; exact hp
      · intro j x hj
        simp only at hf4 hj
        rw [hf4] at hj; simp only [alloc.vec.Vec.set] at hj
        rw [getElem?_set_nat _ _ _ _ ht'] at hj
        split at hj
        · cases hj; exact hp
        · exact hl1 j x hj

theorem ipcShape_inbox {ipc : Ipc} (S : IpcShape ipc) (i : Std.Usize)
    (x : Option capabilities.core.ipc.types.Delivered) :
    IpcShape { ipc with inbox := ipc.inbox.set i x } where
  space := S.space
  inbox := by simpa [alloc.vec.Vec.set] using S.inbox
  reply := S.reply
  qheads := S.qheads
  owed := S.owed
  next := S.next
  qtails := S.qtails
  links := S.links

theorem ipcShape_reply {ipc : Ipc} (S : IpcShape ipc) (i : Std.Usize) (x : Option Std.U32)
    (hx : ∀ q, x = some q → q.val < ipc.th.length) :
    IpcShape { ipc with reply_to := ipc.reply_to.set i x } where
  space := S.space
  inbox := S.inbox
  reply := by simpa [alloc.vec.Vec.set] using S.reply
  qheads := S.qheads
  owed := fun p q h => by
    simp only [alloc.vec.Vec.set, List.getElem?_set] at h
    split at h
    · split at h
      · cases h; exact hx q rfl
      · cases h
    · exact S.owed p q h
  next := S.next
  qtails := S.qtails
  links := S.links

/-- **Reply keeps `IpcShape`.** -/
theorem reply_shape (ipc : Ipc) (clock : Std.U64) (c : Std.U32) (msg : Msg) (S : IpcShape ipc) :
    capabilities.core.ipc.reply.reply ipc clock c msg ⦃ r => IpcShape r.2.1 ⦄ := by
  unfold capabilities.core.ipc.reply.reply
  rw [running_spec]; simp only [bind_tc_ok, lift]
  split
  swap
  · simpa using S
  rename_i hrun
  have hc : c.val < ipc.th.length := by
    unfold runB at hrun
    cases e : ipc.th.val[c.val]? with
    | none => rw [e] at hrun; cases hrun
    | some _ => exact (List.getElem?_eq_some_iff.mp e).1
  have hcr : (UScalar.cast .Usize c).val < ipc.reply_to.length := by
    rw [cast_u32_usize, ← S.reply]; exact hc
  simp only [alloc.vec.Vec.index_slice_index, iu_eq _ _ hcr, bind_tc_ok]
  split
  · simpa using S
  rename_i q hq0
  have hq : q.val < ipc.th.length :=
    S.owed _ q (by rw [List.getElem?_eq_getElem (by simpa using hcr), ← hq0]; simp [cast_u32_usize])
  unfold capabilities.core.ipc.rule.tick
  simp only [lift, bind_tc_ok]
  rcases hn : U64.checked_add clock 1#u64 with _ | n
  · simp [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from, S]
  simp only [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok,
    alloc.vec.Vec.index_mut_slice_index]
  step as ⟨x1, f1, hx1, hf1⟩
  · rw [cast_u32_usize, ← S.inbox]; exact hq
  step as ⟨x2, f2, hx2, hf2⟩
  step as ⟨x3, f3, hx3, hf3⟩
  rw [hf1, hf2, hf3]
  exact ipcShape_reply (ipcShape_inbox (ipcShape_th S _ _) _ _) _ none (fun q h => by cases h)

end NonosExtraction.CapCoreView
