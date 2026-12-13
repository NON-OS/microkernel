/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The user DMA window hands out a range only from free space**, on the
extracted `reserve` of `src/hardware/broker/va_window.rs`.
`reserve_spec`: for well-formed free ranges, `reserve` never panics.
An address it answers starts either the first free range that fits,
which is removed or starts after the request, or the untouched space at
`top`, which moves up by the request and stays at or below `end`; the
free ranges stay well formed and `end` is unchanged. It answers none,
changing nothing, only for an empty request or when no free range fits
and the space above `top` is too short.
-/

import NonosExtraction.VaWindowFitRefinement

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_va_window

set_option linter.hashCommand false

namespace NonosExtraction.IovaHoles

theorem reserve_spec (w : hardware.broker.va_window.VaWindow) (bytes : Std.U64)
    (hwf : Wf w.free.val) :
    w.reserve bytes ⦃ r =>
      match r.1 with
      | none => r.2 = w ∧ (bytes.val = 0 ∨
          ((∀ k, ¬ fitsAt w.free.val bytes.val k) ∧ w.end.val < w.top.val + bytes.val))
      | some a => 0 < bytes.val ∧ r.2.end = w.end ∧ Wf r.2.free.val ∧
          ((∃ i e, w.free.val[i]? = some (a, e) ∧ a.val + bytes.val ≤ e.val ∧
              (∀ k < i, ¬ fitsAt w.free.val bytes.val k) ∧ r.2.top = w.top ∧
              (if a.val + bytes.val = e.val then r.2.free.val = w.free.val.eraseIdx i
               else ∃ s : Std.U64, s.val = a.val + bytes.val ∧ r.2.free.val = w.free.val.set i (s, e))) ∨
           ((∀ k, ¬ fitsAt w.free.val bytes.val k) ∧ a = w.top ∧
              r.2.top.val = a.val + bytes.val ∧ r.2.top.val ≤ w.end.val ∧ r.2.free = w.free)) ⦄ := by
  unfold hardware.broker.va_window.VaWindow.reserve
  split
  · exact (WP.spec_ok _).mpr ⟨rfl, Or.inl (by simp [*])⟩
  rename_i hb0
  have hb : 0 < bytes.val := by
    have : bytes.val ≠ 0 := fun h => hb0 (by scalar_tac)
    omega
  step with va_first_fit_spec w.free.deref bytes (by simpa [alloc.vec.Vec.deref] using hwf) hb
  simp only [alloc.vec.Vec.deref, Slice.length] at r_post
  cases r with
  | none =>
    have hnf : ∀ k, ¬ fitsAt w.free.val bytes.val k := fun k hk => by
      by_cases hkl : k < w.free.val.length
      · exact r_post k hkl hk
      · obtain ⟨_, _, hg, _⟩ := hk
        rw [List.getElem?_eq_none (by omega)] at hg; cases hg
    have hc := U64.checked_add_bv_spec w.top bytes
    rcases hco : U64.checked_add w.top bytes with _ | n <;> simp only [hco] at hc
    · simp only [lift, bind_tc_ok, core.option.Option.filter,
        core.option.Option.Insts.CoreOpsTry_traitTry.branch,
        core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual]
      exact (WP.spec_ok _).mpr ⟨rfl, Or.inr ⟨hnf, by scalar_tac⟩⟩
    · by_cases hn : n.val ≤ w.end.val
      · have hle : n ≤ w.end := by scalar_tac
        simp only [lift, bind_tc_ok, core.option.Option.filter,
          hardware.broker.va_window.VaWindow.reserve.closure.Insts.CoreOpsFunctionFnOnceTupleSharedU64Bool.call_once,
          hle, decide_true, if_true, core.option.Option.Insts.CoreOpsTry_traitTry.branch]
        exact (WP.spec_ok _).mpr ⟨hb, rfl, hwf, Or.inr ⟨hnf, rfl, hc.2.1, hn, rfl⟩⟩
      · have hle : ¬ n ≤ w.end := by scalar_tac
        simp only [lift, bind_tc_ok, core.option.Option.filter,
          hardware.broker.va_window.VaWindow.reserve.closure.Insts.CoreOpsFunctionFnOnceTupleSharedU64Bool.call_once,
          hle, decide_false, Bool.false_eq_true, if_false,
          core.option.Option.Insts.CoreOpsTry_traitTry.branch,
          core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual]
        exact (WP.spec_ok _).mpr ⟨rfl, Or.inr ⟨hnf, by scalar_tac⟩⟩
  | some i =>
    obtain ⟨hi, ⟨s0, e0, hget, hpos, hle⟩, hlt⟩ := r_post
    have hil : i.val < w.free.val.length := by scalar_tac
    simp only [alloc.vec.Vec.remove, hil, dif_pos]
    step*
    all_goals have hse : (s1, e) = (s0, e0) := by rw [s1_post]; exact Option.some_inj.mp (by rw [← List.getElem?_eq_getElem hil]; exact hget)
    all_goals simp only [Prod.mk.injEq] at hse
    all_goals obtain ⟨rfl, rfl⟩ := hse
    · scalar_tac
    · have he : s1.val + bytes.val = e.val := by
        have := congrArg UScalar.val ‹i1 = bytes›; omega
      refine ⟨hb, fun h hm => hwf h (List.mem_of_mem_eraseIdx hm), Or.inl ⟨i.val, e, hget, hle, hlt, ?_⟩⟩
      rw [if_pos he]
    · scalar_tac
    · have hne : s1.val + bytes.val ≠ e.val := by
        intro h; apply ‹¬ i1 = bytes›; scalar_tac
      refine ⟨hb, ?_, Or.inl ⟨i.val, e, hget, hle, hlt, ?_⟩⟩
      · intro h hm
        simp only [__post2, alloc.vec.Vec.set_val_eq] at hm
        rcases List.mem_or_eq_of_mem_set hm with hm | hm
        · exact hwf h hm
        · subst hm; scalar_tac
      · rw [if_neg hne]; exact ⟨rest, rest_post, by simp [__post2, alloc.vec.Vec.set_val_eq]⟩

#print axioms reserve_spec

end NonosExtraction.IovaHoles
