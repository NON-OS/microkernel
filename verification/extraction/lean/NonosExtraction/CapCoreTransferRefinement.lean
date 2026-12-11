/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**IPC transfer refines `Formal.Cap.Step.transfer`**, on the extracted code
of `src/capabilities/core/ipc/transfer.rs`. A transfer that answers `Ok`
moves the specification by its `transfer` step; one that answers `Err`
changes neither the tables nor the clock.

Two facts about the IPC state are premises. `IpcRel` says the specification
threads are the extracted ones: a running thread runs, a thread blocked in a
receive is blocked on the same endpoint through the same handle, each acts on
the same table when the index of that table is below the number of tables, and a
the head of queue is a thread. `QueuesNamed` says the
receiver at the head of the queue of an endpoint is blocked on that endpoint and
not on an older object that had the same queue index.
-/

import NonosExtraction.CapCoreIpcViewRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The extracted IPC state as those of the specification. -/
structure IpcRel (ipc : Ipc) (n : Nat) (s : Formal.Cap.Ipc) : Prop where
  len : ipc.th.length ≤ ipc.space.length
  run : ∀ p : Std.U32, runB ipc p = true → s.th p.val = .running
  space : ∀ p : Std.U32, p.val < ipc.space.length → (spaceV ipc p).val < n →
    s.space p.val = (spaceV ipc p).val
  recv : ∀ (p : Std.U32) e h l, ipc.th.val[p.val]? = some (.RecvBlocked e h l) →
    s.th p.val = .recvBlocked e.val h.val
  heads : ∀ o x, headV ipc o = some x → x.val < ipc.th.length

/-- The receiver at the head of the queue of an endpoint is blocked on it. -/
def QueuesNamed (t : Tables) (ipc : Ipc) : Prop :=
  ∀ y (k : Cap) x e h l, cell t y = some k → k.kind = capabilities.core.types.KIND_ENDPOINT →
    headV ipc k.object = some x → ipc.th.val[x.val]? = some (.RecvBlocked e h l) → e = k.object

theorem testBit_of_and {x : Std.U16} {n : Nat} {m : Std.U16} (hm : m.val = 2 ^ n)
    (h : (x &&& m) ≠ 0#u16) : x.val.testBit n = true := by
  by_contra hb
  apply h
  apply UScalar.eq_of_val_eq
  rw [UScalar.val_and]
  show _ = 0
  apply Nat.eq_of_testBit_eq
  intro i
  rw [Nat.testBit_and, hm, Nat.testBit_two_pow, Nat.zero_testBit]
  by_cases hi : n = i
  · subst hi; simp at hb; simp [hb]
  · simp [hi]

theorem liveN_of_liveB {t : Tables} {p : Std.U32} (h : liveB t p = true) : liveN t p.val = true := by
  unfold liveN; rw [if_pos (by scalar_tac)]; exact h

theorem lt_of_liveB {t : Tables} {p : Std.U32} (h : liveB t p = true) : p.val < t.length := by
  unfold liveB at h
  cases e : t.val[p.val]? with
  | none => rw [e] at h; cases h
  | some _ => exact (List.getElem?_eq_some_iff.mp e).1

theorem lt_of_liveN {t : Tables} {p : Nat} (h : liveN t p = true) : p < t.length := by
  unfold liveN at h
  split at h
  · cases e : t.val[p]? with
    | none => rw [e] at h; cases h
    | some _ => exact (List.getElem?_eq_some_iff.mp e).1
  · cases h

theorem lt_of_cell {t : Tables} {s : SlotRef} {k : Cap} (h : cell t s = some k) :
    s.pid.val < t.length := by
  unfold cell at h
  cases e : t.val[s.pid.val]? with
  | none => rw [e] at h; cases h
  | some _ => exact (List.getElem?_eq_some_iff.mp e).1

theorem transfer_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (ipc : Ipc) (clock : Std.U64) (c ep src : Std.U32)
    (hslots : P.slots = 4096) (hsend : P.sendRight = 0) (hgrant : P.grantRight = 2)
    (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096) (hcls : ClassesNamed P kd t)
    (hkd : KindsNamed kd) (R : IpcRel ipc t.length base.ipc) (Q : QueuesNamed t ipc) :
    capabilities.core.ipc.transfer.transfer t ipc clock c ep src ⦃ r =>
      (∀ x, r.1 = .Ok x → Formal.Cap.Step P (abs kd base t clock) (abs kd base r.2.1 r.2.2)) ∧
      (∀ e, r.1 = .Err e → r.2 = (t, clock)) ⦄ := by
  unfold capabilities.core.ipc.transfer.transfer
  simp only [right_send, right_grant, bind_tc_ok]
  step with endpoint_spec t ipc c ep 1#u16
  rcases r with ke | er
  swap
  · simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.convert.FromSame.from]
  obtain ⟨hlive, hrun, hke, hkind, hq, hsr⟩ := r_post ke rfl
  simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok, lift, space_of_spec,
    handle_ok_spec, get_spec]
  have FR : ∀ e : capabilities.core.ipc.types.IpcError,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual Std.U32
        (core.convert.FromSame capabilities.core.ipc.types.IpcError) (.Err e) = ok (.Err e) := by
    intro e; rfl
  split
  · simp
  rename_i hgr
  split
  swap
  · simp
  rename_i hos
  split
  · simp
  rename_i k hk
  step with peek_spec ipc ke.object hq (fun x hx => R.heads _ x hx)
  rcases o1 with _ | ⟨r2, land⟩
  · simp [core.option.Option.ok_or, FR]
  obtain ⟨hhead, e', h', hth⟩ := o1_post r2 land rfl
  simp only [core.option.Option.ok_or, bind_tc_ok]
  show WP.spec (if land = 0#u32 then _ else _) _
  split
  · simp
  rename_i hl0
  split
  swap
  · simp
  rename_i hod
  split
  · simp
  rename_i hdn
  step with admits_has t (spaceV ipc r2) k.class
  split
  swap
  · simp
  rename_i hadm
  unfold capabilities.core.ipc.rule.tick
  simp only [lift, bind_tc_ok]
  rcases hn : U64.checked_add clock 1#u64 with _ | n
  · simp [core.option.Option.ok_or, FR]
  simp only [core.option.Option.ok_or, bind_tc_ok, put_spec, WP.spec_ok]
  refine ⟨fun _ _ => ?_, fun e h => by cases h⟩
  have hA := b3_post hadm
  have hokd := okB_facts hrow hod
  have hdnone : cell t ⟨spaceV ipc r2, land⟩ = none := by
    cases e : cell t ⟨spaceV ipc r2, land⟩
    · rfl
    · rw [e] at hdn; simp at hdn
  have hr2 : r2.val < ipc.th.length := R.heads _ r2 hhead
  have he' : e' = ke.object := Q _ ke r2 e' h' land hke hkind hhead hth
  have hc : c.val < ipc.th.length := by
    unfold runB at hrun
    cases e : ipc.th.val[c.val]? with
    | none => rw [e] at hrun; cases hrun
    | some _ => exact (List.getElem?_eq_some_iff.mp e).1
  have hacts : Formal.Cap.Acts (abs kd base t clock) (spaceV ipc c).val := by
    refine ⟨?_, c.val, R.run c hrun, R.space c (Nat.lt_of_lt_of_le hc R.len) (lt_of_liveB hlive)⟩
    rw [maskOf_abs kd base t clock _ (liveN_of_liveB hlive)]; simp
  have hlook_e : (abs kd base t clock).lookup ⟨(spaceV ipc c).val, ep.val⟩ = some (absCap kd ke) := by
    have := lookup_abs_slot kd base t clock ⟨spaceV ipc c, ep⟩; rw [hke] at this; exact this
  have hlook : (abs kd base t clock).lookup ⟨(spaceV ipc c).val, src.val⟩ = some (absCap kd k) := by
    have := lookup_abs_slot kd base t clock ⟨spaceV ipc c, src⟩; rw [hk] at this; exact this
  have hlands : Formal.Cap.Lands P (abs kd base t clock) ⟨(spaceV ipc r2).val, land.val⟩
      (P.classOf (absCap kd k).obj (absCap kd k).kind) := by
    have h4 : land.val < P.slots := by rw [hslots]; exact hokd.2.2
    refine ⟨maskN t (spaceV ipc r2).val, maskOf_abs kd base t clock _ hA.1, hokd.2.1, h4, ?_, ?_⟩
    · have := lookup_abs_slot kd base t clock ⟨spaceV ipc r2, land⟩; rw [hdnone] at this; exact this
    · show Formal.has (maskN t (spaceV ipc r2).val) (P.classOf k.object.val (kd k.kind)) = true
      rw [hcls ⟨spaceV ipc c, src⟩ k hk]; exact hA.2
  have hkd' : (absCap kd ke).kind = .endpoint := by simp only [absCap]; rw [hkind]; exact hkd.1
  have hg : Formal.has (absCap kd ke).rights P.grantRight = true := by
    rw [hgrant]; exact testBit_of_and (m := 4#u16) (by rfl) hgr
  have hs : Formal.has (absCap kd ke).rights P.sendRight = true := by
    rw [hsend]; exact testBit_of_and (m := 1#u16) (by rfl) hsr
  have hrecv : ∃ r, (abs kd base t clock).ipc.th r = .recvBlocked (absCap kd ke).obj h'.val ∧
      (abs kd base t clock).ipc.space r = (spaceV ipc r2).val :=
    ⟨r2.val, by have := R.recv r2 e' h' land hth; rw [he'] at this; exact this, R.space r2 (Nat.lt_of_lt_of_le hr2 R.len) (lt_of_liveN hA.1)⟩
  have e := abs_derive kd base t clock n ⟨spaceV ipc c, src⟩ ⟨spaceV ipc r2, land⟩ k k.rights
    k.badge hod (checked_add_some hn)
  have hx : derived k k.rights k.badge ⟨spaceV ipc c, src⟩ clock =
      { object := k.object, kind := k.kind, «class» := k.class, rights := k.rights,
        badge := k.badge, parent := some ⟨spaceV ipc c, src⟩, born := clock } := rfl
  rw [hx] at e
  rw [e]
  exact Formal.Cap.Step.transfer _ _ ep.val _ src.val _ ⟨(spaceV ipc r2).val, land.val⟩ h'.val
    hlook_e hkd' hg hs hrecv hlook hlands hacts

#print axioms transfer_refines

end NonosExtraction.CapCoreView
