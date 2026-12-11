/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Closing a table**, on the extracted `close` of
`src/capabilities/core/life.rs`, which the last member `leave` calls.
`close` deletes every capability the table holds through `step`, one
Delete per occupied slot, and falls back to reparenting and clearing the
slot by hand only when a Delete is refused.

`delete_succeeds`: a Delete of an occupied slot answers `Ok` whenever the
step clock is not spent, over a well-formed index. So while the clock has
room for one tick per slot, the fallback never runs and every slot goes
through a `Step.delete` (`delete_refines`). `delete_full` states such a
Delete exactly (the slot emptied, its children repointed, one tick, rows
and handles kept), and `step_delete` is the same through `step`, with the
`Step.delete` and the tables kept `Good`.
-/

import NonosExtraction.CapCoreLeaveRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false
set_option linter.unusedSimpArgs false
namespace NonosExtraction.CapCoreView

/-- A Delete of an occupied slot succeeds while the clock is not spent. -/
theorem delete_succeeds (t : Tables) (clock : Std.U64) (c h : Std.U32) (k : Cap)
    (O : IdxOk t) (hpa : ParAddr t) (hsz : 2 * total t + 2 ≤ Usize.max)
    (hk : cell t ⟨c, h⟩ = some k) (hclk : clock.val + 1 ≤ U64.max) :
    capabilities.core.relink.delete t clock c h ⦃ r => r.1 = .Ok () ⦄ := by
  unfold capabilities.core.relink.delete
  have hok : okB t c h = true := okB_of_cell (t := t) (x := ⟨c, h⟩) (by rw [hk]; simp)
  simp only [handle_ok_spec, get_spec, bind_tc_ok, lift, hok, Bool.not_true, Bool.false_eq_true,
    if_false]
  rw [hk]; simp only
  obtain ⟨n, hn1⟩ : ∃ n, U64.checked_add clock 1#u64 = some n := by
    cases e : U64.checked_add clock 1#u64 with
    | none =>
      exfalso
      have := U64.checked_add_bv_spec clock 1#u64
      rw [e] at this; simp at this; scalar_tac
    | some n => exact ⟨n, rfl⟩
  simp only [hn1, Option.isNone_some, Bool.false_eq_true, if_false, if_true]
  rw [if_neg (by simp)]
  have hto : ∀ z, k.parent = some z →
      addrB t z = true ∧ z ≠ ⟨c, h⟩ ∧ ¬ DescV t z ⟨c, h⟩ := by
    intro z hz
    have hpz : parV t ⟨c, h⟩ = some z := by unfold parV; rw [hk]; exact hz
    exact ⟨hpa _ _ hpz, fun e => O.acyc _ (e ▸ DescV.child hpz),
      fun hd => O.acyc _ (descV_trans hd (DescV.child hpz))⟩
  step with reparent_spec t ⟨c, h⟩ k.parent O hto hsz
  simp only [b2_post1, if_true]
  simp only [put_spec, bind_tc_ok]
  unfold capabilities.core.relink.tick
  simp only [lift, hn1, bind_tc_ok]
  rfl

/-- **A successful Delete, exactly**: it answers `Ok`, ticks the clock once,
    empties the slot and repoints its children, and keeps every row and
    the validity of every handle. -/
theorem delete_full (t : Tables) (clock : Std.U64) (c h : Std.U32) (k : Cap)
    (O : IdxOk t) (hpa : ParAddr t) (hsz : 2 * total t + 2 ≤ Usize.max)
    (hk : cell t ⟨c, h⟩ = some k) (hclk : clock.val + 1 ≤ U64.max) :
    capabilities.core.relink.delete t clock c h ⦃ r => r.1 = .Ok () ∧ r.2.2.val = clock.val + 1 ∧
      (∀ y, cell r.2.1 y = if y = ⟨c, h⟩ then none else (cell t y).map (repoint ⟨c, h⟩ k.parent)) ∧
      SameRows t r.2.1 ∧ (∀ pid hd, okB r.2.1 pid hd = okB t pid hd) ⦄ := by
  unfold capabilities.core.relink.delete
  have hok : okB t c h = true := okB_of_cell (t := t) (x := ⟨c, h⟩) (by rw [hk]; simp)
  simp only [handle_ok_spec, get_spec, bind_tc_ok, lift, hok, Bool.false_eq_true, if_false]
  rw [hk]; simp only
  obtain ⟨n, hn1⟩ : ∃ n, U64.checked_add clock 1#u64 = some n := by
    cases e : U64.checked_add clock 1#u64 with
    | none =>
      exfalso
      have := U64.checked_add_bv_spec clock 1#u64
      rw [e] at this; simp at this; scalar_tac
    | some n => exact ⟨n, rfl⟩
  have hnv := checked_add_some hn1
  simp only [hn1, Option.isNone_some, Bool.false_eq_true, if_false, if_true]
  rw [if_neg (by simp)]
  have hto : ∀ z, k.parent = some z →
      addrB t z = true ∧ z ≠ ⟨c, h⟩ ∧ ¬ DescV t z ⟨c, h⟩ := by
    intro z hz
    have hpz : parV t ⟨c, h⟩ = some z := by unfold parV; rw [hk]; exact hz
    exact ⟨hpa _ _ hpz, fun e => O.acyc _ (e ▸ DescV.child hpz),
      fun hd => O.acyc _ (descV_trans hd (DescV.child hpz))⟩
  step with reparent_spec t ⟨c, h⟩ k.parent O hto hsz
  have hrows := b2_post3
  have hokr := b2_post4
  have hcells := b2_post7
  simp only [b2_post1, if_true]
  simp only [put_spec, bind_tc_ok]
  unfold capabilities.core.relink.tick
  simp only [lift, hn1, bind_tc_ok]
  have hc1 : cell tables1 ⟨c, h⟩ ≠ none := by rw [hcells, hk]; simp
  refine ⟨rfl, hnv, fun y => ?_, rows_trans hrows (rows_putV _ _ _), fun pid hd => ?_⟩
  · rw [cell_putV]; by_cases hy : y = ⟨c, h⟩ <;> simp [hy, okB_of_cell hc1, hcells]
  · rw [okB_putV, hokr]

/-- A Delete through `step`, by a live caller of an occupied slot of its own
    table: `delete_full`, a `Step.delete`, and the tables stay `Good`. -/
theorem step_delete (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (t : Tables) (clock : Std.U64) (pid slot : Std.U32) (k : Cap) (G : Good P kd t)
    (h64 : System.Platform.numBits = 64) (hlive : liveB t pid = true)
    (hk : cell t ⟨pid, slot⟩ = some k) (hclk : clock.val + 1 ≤ U64.max)
    (hacts : Formal.Cap.Acts (abs kd base t clock) pid.val) :
    capabilities.core.step.step t clock pid (.Delete slot) ⦃ r =>
      (r.1 = .Ok () ∧ r.2.2.val = clock.val + 1 ∧
        (∀ y, cell r.2.1 y = if y = ⟨pid, slot⟩ then none else (cell t y).map (repoint ⟨pid, slot⟩ k.parent)) ∧
        SameRows t r.2.1 ∧ (∀ p hd, okB r.2.1 p hd = okB t p hd)) ∧
      ((r.1 = .Ok () → Formal.Cap.StepAs P (abs kd base t clock)
        (Formal.Cap.cancelled (abs kd base t clock) (abs kd base r.2.1 r.2.2)) (.delete pid.val slot.val)) ∧
        (r.1 ≠ .Ok () → r.2 = (t, clock))) ∧ Good P kd r.2.1 ⦄ := by
  have hg := step_good P kd t clock pid (.Delete slot) G h64
  have hd : capabilities.core.step.step t clock pid (.Delete slot) ⦃ r =>
      (r.1 = .Ok () ∧ r.2.2.val = clock.val + 1 ∧
        (∀ y, cell r.2.1 y = if y = ⟨pid, slot⟩ then none else (cell t y).map (repoint ⟨pid, slot⟩ k.parent)) ∧
        SameRows t r.2.1 ∧ (∀ p hd, okB r.2.1 p hd = okB t p hd)) ∧
      ((r.1 = .Ok () → Formal.Cap.StepAs P (abs kd base t clock)
        (Formal.Cap.cancelled (abs kd base t clock) (abs kd base r.2.1 r.2.2)) (.delete pid.val slot.val)) ∧
        (r.1 ≠ .Ok () → r.2 = (t, clock))) ⦄ := by
    unfold capabilities.core.step.step
    simp only [live_spec, hlive, Bool.not_true, Bool.false_eq_true, if_false, bind_tc_ok]
    exact spec_and (delete_full t clock pid slot k G.inv.idx G.inv.parAddr (G.fits h64) hk hclk)
      (delete_refines P kd base t clock pid slot G.inv.idx G.inv.parAddr (G.fits h64) hacts)
  apply WP.spec_mono (spec_and hd hg)
  rintro r ⟨⟨a, b⟩, c⟩
  exact ⟨a, b, c⟩

#print axioms delete_succeeds
#print axioms step_delete

end NonosExtraction.CapCoreView
