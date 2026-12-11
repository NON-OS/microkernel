/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`cancel_gone`**, on the extracted code of
`src/capabilities/core/ipc/cancel.rs`, which `close` runs once its Deletes
are done. `cancel_gone_ok`: a thread blocked in send or receive through a
slot that holds nothing runs (`cgTh`); every other thread keeps its state,
and the table each thread acts on, its delivery and its owed reply are
kept. Stated for a `cancel_gone` that returns: `unlink` walks a queue and
need not end on a malformed one. `loop_ok_ind` is the induction principle
for a loop that returned.
-/

import NonosExtraction.CapCoreCloseLoopRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false
set_option linter.unusedSimpArgs false
namespace NonosExtraction.CapCoreView

/-- Partial correctness of a loop that returned: an invariant every turn
    keeps, with a measure that falls, holds of the result. -/
theorem loop_ok_ind {α β : Type} (body : α → Result (ControlFlow α β)) (inv : α → Prop)
    (post : β → Prop) (measure : α → Nat)
    (hb : ∀ x, inv x → ∀ r, body x = ok r →
      match r with | .done y => post y | .cont x' => inv x' ∧ measure x' < measure x) :
    ∀ x y, inv x → loop body x = ok y → post y := by
  intro x
  induction hm : measure x using Nat.strong_induction_on generalizing x with
  | _ n ih =>
    intro y hx hl
    rw [loop] at hl
    cases e : body x with
    | ok r =>
      rw [e] at hl
      have := hb x hx r e
      cases r with
      | cont x' =>
        simp only at hl this
        exact ih (measure x') (by omega) x' rfl y this.1 hl
      | done z =>
        simp only at hl this
        cases hl; exact this
    | fail _ => rw [e] at hl; cases hl
    | div => rw [e] at hl; cases hl

/-- A thread state after `cancel_gone` over `tables`: blocked through a slot
    that holds nothing, it runs; otherwise it stays. `sp` is the table each
    thread acts on. -/
def cgTh (tables : Tables) (sp : List Std.U32) (q : Nat) (x : TSt) : TSt :=
  match x with
  | .SendBlocked _ h _ _ _ =>
    if cell tables ⟨(sp[q]?).getD capabilities.core.ipc.types.NO_TABLE, h⟩ = none then .Running else x
  | .RecvBlocked _ h _ =>
    if cell tables ⟨(sp[q]?).getD capabilities.core.ipc.types.NO_TABLE, h⟩ = none then .Running else x
  | _ => x

/-- The running state of the `cancel_gone` loop: the threads before `p` are
    cancelled, the rest untouched, and nothing but `th` and the queues moved. -/
def CgInv (tables : Tables) (ipc : Ipc) (st : Ipc × Std.Usize × Std.Usize) : Prop :=
  st.1.space = ipc.space ∧ st.1.inbox = ipc.inbox ∧ st.1.reply_to = ipc.reply_to ∧
  st.1.th.val.length = ipc.th.val.length ∧ st.2.2.val ≤ ipc.th.val.length ∧
  ∀ q, st.1.th.val[q]? =
    if q < st.2.2.val then (ipc.th.val[q]?).map (cgTh tables ipc.space.val q) else ipc.th.val[q]?

abbrev CgOut := alloc.vec.Vec TSt × alloc.vec.Vec Std.U32 × alloc.vec.Vec (Option Std.U32) ×
  alloc.vec.Vec capabilities.core.ipc.types.Queue × alloc.vec.Vec (Option capabilities.core.ipc.types.Delivered) ×
  alloc.vec.Vec (Option Std.U32) × Std.Usize

/-- What `cancel_gone` leaves, read off the result of its loop. -/
def CgPost (tables : Tables) (ipc : Ipc) (y : CgOut) : Prop :=
  y.2.1 = ipc.space ∧ y.2.2.2.2.1 = ipc.inbox ∧ y.2.2.2.2.2.1 = ipc.reply_to ∧
  y.1.val.length = ipc.th.val.length ∧
  ∀ q, y.1.val[q]? = (ipc.th.val[q]?).map (cgTh tables ipc.space.val q)

theorem cancel_gone_body (tables : Tables) (ipc : Ipc) (hL : ipc.th.val.length ≤ 2 ^ 32) :
    ∀ x, CgInv tables ipc x → ∀ r, capabilities.core.ipc.cancel.cancel_gone_loop.body tables x.1 x.2.1 x.2.2 = ok r →
      match r with
      | .done y => CgPost tables ipc y
      | .cont x' => CgInv tables ipc x' ∧ ipc.th.val.length - x'.2.2.val < ipc.th.val.length - x.2.2.val := by
  rintro ⟨i1, w, p⟩ ⟨hsp, hin, hre, hlen, hp, hth⟩ r e
  simp only at hsp hin hre hlen hp hth
  unfold capabilities.core.ipc.cancel.cancel_gone_loop.body at e
  simp only [bind_tc_ok] at e
  split at e
  swap
  · -- done: every thread is past
    rename_i hge
    injection e with e; subst e
    have hpL : p.val = ipc.th.val.length := by
      have : ipc.th.val.length ≤ p.val := by
        have := hge; simp only [alloc.vec.Vec.len, UScalar.lt_equiv, not_lt] at this; scalar_tac
      omega
    refine ⟨hsp, hin, hre, hlen, fun q => ?_⟩
    rw [hth q]
    split
    · rfl
    · rename_i hq
      rw [List.getElem?_eq_none (by omega)]; rfl
  rename_i hlt
  have hpl : p.val < i1.th.val.length := by scalar_tac
  obtain ⟨t, et, e⟩ := bind_ok_inv e
  simp only [alloc.vec.Vec.index_slice_index] at et
  rw [iu_eq _ _ hpl] at et
  injection et with et
  subst et
  have hx : i1.th.val[p.val]? = some (i1.th.val[p.val]'hpl) := List.getElem?_eq_getElem hpl
  revert e hx
  generalize (i1.th.val[p.val]'hpl) = x
  intro e hx
  have hip : ipc.th.val[p.val]? = some x := by
    have := hth p.val; rw [if_neg (by omega), hx] at this; exact this.symm
  have hcp : (UScalar.cast .U32 p).val = p.val := by
    rw [UScalar.cast_val_eq]; exact Nat.mod_eq_of_lt (by simp [UScalarTy.numBits]; omega)
  have hsv : (spaceV i1 (UScalar.cast .U32 p)) =
      (ipc.space.val[p.val]?).getD capabilities.core.ipc.types.NO_TABLE := by
    unfold spaceV; rw [hcp, hsp]
  obtain ⟨th', eth, e⟩ := bind_ok_inv e
  obtain ⟨tup, etup, e⟩ := bind_ok_inv e
  have hkey : tup.2.1 = i1.space ∧ tup.2.2.2.2.1 = i1.inbox ∧ tup.2.2.2.2.2.1 = i1.reply_to ∧
      tup.1.val = i1.th.val.set p.val (cgTh tables ipc.space.val p.val x) := by
    have hself : i1.th.val.set p.val x = i1.th.val := by
      have hxe : i1.th.val[p.val]'hpl = x := by
        rw [List.getElem?_eq_getElem hpl] at hx; exact Option.some.inj hx
      rw [← hxe]; exact List.set_getElem_self hpl
    cases x with
    | Running =>
      injection eth with eth; subst eth; injection etup with etup; subst etup
      exact ⟨rfl, rfl, rfl, by simp only [cgTh]; exact hself.symm⟩
    | ReplyWait sv =>
      injection eth with eth; subst eth; injection etup with etup; subst etup
      exact ⟨rfl, rfl, rfl, by simp only [cgTh]; exact hself.symm⟩
    | SendBlocked ep h a b c =>
      injection eth with eth; subst eth
      simp only [lift, bind_tc_ok, space_of_spec, get_spec, hsv] at etup
      unfold cgTh; dsimp only
      change (if core.option.Option.is_none (cell tables ⟨_, h⟩) = true then _ else _) = ok tup at etup
      split at etup
      · rename_i hn
        have hn' : cell tables ⟨(ipc.space.val[p.val]?).getD capabilities.core.ipc.types.NO_TABLE, h⟩ = none := by
          simpa [core.option.Option.is_none] using hn
        rw [if_pos hn']
        obtain ⟨ipc1, eu, etup⟩ := bind_ok_inv etup
        obtain ⟨⟨y1, f1⟩, em, etup⟩ := bind_ok_inv etup
        obtain ⟨w2, _, etup⟩ := bind_ok_inv etup
        injection etup with etup; subst etup
        obtain ⟨k1, k2, k3, k4⟩ := unlink_keeps _ _ _ _ eu
        rw [(imu_ok_inv em).2]
        exact ⟨k2, k3, k4, by simp [alloc.vec.Vec.set, k1]⟩
      · rename_i hn
        have hn' : cell tables ⟨(ipc.space.val[p.val]?).getD capabilities.core.ipc.types.NO_TABLE, h⟩ ≠ none := by
          intro h0; apply hn; simp [core.option.Option.is_none, h0]
        rw [if_neg hn']
        injection etup with etup; subst etup
        exact ⟨rfl, rfl, rfl, hself.symm⟩
    | RecvBlocked ep h a =>
      injection eth with eth; subst eth
      simp only [lift, bind_tc_ok, space_of_spec, get_spec, hsv] at etup
      unfold cgTh; dsimp only
      change (if core.option.Option.is_none (cell tables ⟨_, h⟩) = true then _ else _) = ok tup at etup
      split at etup
      · rename_i hn
        have hn' : cell tables ⟨(ipc.space.val[p.val]?).getD capabilities.core.ipc.types.NO_TABLE, h⟩ = none := by
          simpa [core.option.Option.is_none] using hn
        rw [if_pos hn']
        obtain ⟨ipc1, eu, etup⟩ := bind_ok_inv etup
        obtain ⟨⟨y1, f1⟩, em, etup⟩ := bind_ok_inv etup
        obtain ⟨w2, _, etup⟩ := bind_ok_inv etup
        injection etup with etup; subst etup
        obtain ⟨k1, k2, k3, k4⟩ := unlink_keeps _ _ _ _ eu
        rw [(imu_ok_inv em).2]
        exact ⟨k2, k3, k4, by simp [alloc.vec.Vec.set, k1]⟩
      · rename_i hn
        have hn' : cell tables ⟨(ipc.space.val[p.val]?).getD capabilities.core.ipc.types.NO_TABLE, h⟩ ≠ none := by
          intro h0; apply hn; simp [core.option.Option.is_none, h0]
        rw [if_neg hn']
        injection etup with etup; subst etup
        exact ⟨rfl, rfl, rfl, hself.symm⟩
  obtain ⟨k1, k2, k3, k4⟩ := hkey
  rcases tup with ⟨v, v1, v2, v3, v4, v5, woken1⟩
  simp only at k1 k2 k3 k4
  obtain ⟨p1, ep1, e⟩ := bind_ok_inv e
  have hp1 : p1.val = p.val + 1 := by
    have := UScalar.add_equiv p 1#usize
    rw [ep1] at this; rw [this.2.1]; rfl
  injection e with e; subst e
  unfold CgInv; dsimp only
  refine ⟨⟨by rw [k1, hsp], by rw [k2, hin], by rw [k3, hre], by rw [k4]; simp [hlen], by omega, fun q => ?_⟩,
    by omega⟩
  rw [k4]
  by_cases hq : q = p.val
  · subst hq
    rw [List.getElem?_set_self hpl, if_pos (by omega), hip]; rfl
  · rw [List.getElem?_set_ne (Ne.symm hq), hth q]
    by_cases hq' : q < p.val
    · rw [if_pos hq', if_pos (by omega)]
    · rw [if_neg hq', if_neg (by omega)]

/-- **`cancel_gone` cancels exactly the threads blocked through an empty
    slot**: every such thread runs, every other one keeps its state, and the
    tables each thread acts on, its deliveries and owed replies are kept. -/
theorem cancel_gone_ok (tables : Tables) (ipc : Ipc) (w : Std.Usize) (ipc' : Ipc)
    (hL : ipc.th.val.length ≤ 2 ^ 32)
    (e : capabilities.core.ipc.cancel.cancel_gone tables ipc = ok (w, ipc')) :
    ipc'.space = ipc.space ∧ ipc'.inbox = ipc.inbox ∧ ipc'.reply_to = ipc.reply_to ∧
      ipc'.th.val.length = ipc.th.val.length ∧
      ∀ q, ipc'.th.val[q]? = (ipc.th.val[q]?).map (cgTh tables ipc.space.val q) := by
  unfold capabilities.core.ipc.cancel.cancel_gone at e
  obtain ⟨y, ey, e⟩ := bind_ok_inv e
  have hy : CgPost tables ipc y := by
    unfold capabilities.core.ipc.cancel.cancel_gone_loop at ey
    refine loop_ok_ind _ (CgInv tables ipc) (CgPost tables ipc)
      (fun st => ipc.th.val.length - st.2.2.val) ?_ (ipc, 0#usize, 0#usize) y ?_ ey
    · rintro ⟨a, b, c⟩ hx r er
      have := cancel_gone_body tables ipc hL (a, b, c) hx r er
      cases r <;> exact this
    · refine ⟨rfl, rfl, rfl, rfl, by simp, fun q => ?_⟩
      simp
  rcases y with ⟨v, v1, v2, v3, v4, v5, woken⟩
  injection e with e; injection e with _ e; subst e
  exact hy

#print axioms cancel_gone_ok

end NonosExtraction.CapCoreView
