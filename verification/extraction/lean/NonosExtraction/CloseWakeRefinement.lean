/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Pieces of a process close that keep a state fit for the next call (F-6).**
`rows_len`: tables with the same rows have the same length; `cell_zero`:
handle zero names no cell. `wake_th`: the
wake of the caller owed a reply only turns one thread `Running`.
`close_blk`: after the cancel, the wake and the reset of the closed thread,
every thread still blocked was blocked before with the same state.
-/

import NonosExtraction.CapCoreLifeReadyRefinement
import NonosExtraction.CapCoreLeaveLastRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem rows_len {t u : Tables} (h : SameRows t u) : u.val.length = t.val.length := by
  apply Nat.le_antisymm <;> by_contra hc
  · have := h t.val.length
    rw [List.getElem?_eq_none (l := t.val) (Nat.le_refl _),
      List.getElem?_eq_getElem (l := u.val) (by omega)] at this; cases this
  · have := h u.val.length
    rw [List.getElem?_eq_none (l := u.val) (Nat.le_refl _),
      List.getElem?_eq_getElem (l := t.val) (by omega)] at this; cases this

theorem cell_zero (t : Tables) (pid : Std.U32) :
    ∀ hd : Std.U32, hd.val < (1#usize : Std.Usize).val → cell t ⟨pid, hd⟩ = none := by
  intro hd hlt
  have h0 : hd.val = 0 := by simp at hlt; omega
  unfold cell; split
  · rw [if_neg (fun hc => hc.2 h0)]
  · rfl

theorem wake_th (th v3 : alloc.vec.Vec TSt) (r0 : Option Std.U32)
    (ev3 : (match r0 with
      | none => ok th
      | some caller => do
        let (_, b) ← alloc.vec.Vec.index_mut
          (core.slice.index.SliceIndexUsizeSlice capabilities.core.ipc.types.TState) th
          (UScalar.cast UScalarTy.Usize caller)
        ok (b capabilities.core.ipc.types.TState.Running)) = ok v3) :
    v3.val.length = th.val.length ∧ ∀ (q : Nat) (x : TSt), v3.val[q]? = some x →
      x = capabilities.core.ipc.types.TState.Running ∨ th.val[q]? = some x := by
  split at ev3
  · injection ev3 with ev3; subst ev3; exact ⟨rfl, fun q x hx => Or.inr hx⟩
  · simp only [alloc.vec.Vec.index_mut_slice_index] at ev3
    obtain ⟨⟨_, f⟩, e1, e2⟩ := bind_ok_inv ev3
    obtain ⟨_, fe⟩ := imu_ok_inv e1
    subst fe; injection e2 with e2; subst e2
    exact ⟨by simp, fun q x hx => set_get _ _ _ _ _ hx⟩

theorem close_blk (t : Tables) (n : Nat) (th0 th3 v3 th5 : List TSt) (sp0 : List Std.U32)
    (i : Nat) (hi : i < v3.length) (h5 : th5 = v3.set i capabilities.core.ipc.types.TState.Running)
    (hv : ∀ (q : Nat) (x : TSt), v3[q]? = some x →
      x = capabilities.core.ipc.types.TState.Running ∨ th3[q]? = some x)
    (cth : ∀ q, th3[q]? = Option.map (cgTh t sp0 q) th0[q]?)
    (blk : ∀ q x y, th0[q]? = some x → sp0[q]? = some y →
      (tAbs x).slot ≠ none → spaceAbs n q y = y.val)
    (q : Nat) (x : TSt) (y : Std.U32) (a : th5[q]? = some x)
    (b : sp0[q]? = some y) (c : (tAbs x).slot ≠ none) : spaceAbs n q y = y.val := by
  subst h5
  by_cases hq : q = i
  · subst hq; rw [List.getElem?_set_self hi] at a; cases a
    simp [tAbs, Formal.Cap.TState.slot] at c
  rw [List.getElem?_set_ne (Ne.symm hq)] at a
  rcases hv q x a with rfl | a3
  · simp [tAbs, Formal.Cap.TState.slot] at c
  rw [cth q] at a3
  cases e0 : th0[q]? with
  | none => rw [e0] at a3; cases a3
  | some x0 =>
    rw [e0] at a3; simp only [Option.map_some, Option.some.injEq] at a3; subst a3
    rw [cgTh_blocked t sp0 q x0 c] at c
    exact blk q x0 y e0 b c

end NonosExtraction.CapCoreView
