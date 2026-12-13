/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The TPM2 table decoder never panics, and a table it accepts is
checksummed**, on the extracted `decode` of
`src/security/tpm/transport/tpm2_table.rs`. `decode_spec`: on any bytes,
`decode` never panics; when it answers `Ok`, there is a table length
between 52 and 4096 bytes and within the bytes given, the bytes up to
it sum to zero modulo 256, and the event log area is present exactly
when that length reaches 76 bytes.
-/

import NonosExtraction.Tpm2TableSumRefinement

open Aeneas Aeneas.Std Result
open nonos_m_security_tpm_transport_tpm2_table

set_option linter.hashCommand false

namespace NonosExtraction.Tpm2Table

open security.tpm.transport.tpm2_table in
theorem u32_at_ok (t : Slice Std.U8) (a : Std.Usize) (h : a.val + 4 ≤ t.length) :
    u32_at t a ⦃ _ => True ⦄ := by
  unfold u32_at; step*

open security.tpm.transport.tpm2_table in
theorem u64_at_ok (t : Slice Std.U8) (a : Std.Usize) (h : a.val + 8 ≤ t.length) :
    u64_at t a ⦃ _ => True ⦄ := by
  unfold u64_at
  step with u32_at_ok
  simp only [lift, bind_tc_ok]
  step
  step with u32_at_ok
  step with U64.ShiftLeft_IScalar_spec

open security.tpm.transport.tpm2_table in
theorem len_ok (s : Slice Std.U8) (h : s.length = 4) :
    decode.closure.Insts.CoreOpsFunctionFnOnceTupleSharedSliceU8Usize.call_once () s ⦃ _ => True ⦄ := by
  unfold decode.closure.Insts.CoreOpsFunctionFnOnceTupleSharedSliceU8Usize.call_once; step*

open security.tpm.transport.tpm2_table in
theorem bounds_spec (len : Std.Usize) (s : Slice Std.U8) :
    decode.closure_1.Insts.CoreOpsFunctionFnOnceTupleSharedSharedSliceU8Bool.call_once len s ⦃ b =>
      b = true → 52 ≤ len.val ∧ len.val ≤ 4096 ⦄ := by
  unfold decode.closure_1.Insts.CoreOpsFunctionFnOnceTupleSharedSharedSliceU8Bool.call_once
  simp only [core.ops.range.RangeInclusive.new, core.ops.range.RangeInclusive.contains, bind_tc_ok, MIN_LEN, MAX_LEN,
    core.cmp.impls.PartialOrdUsize.le, core.cmp.impls.PartialOrdUsize.lt, liftFun2, Bool.false_eq_true, if_false]
  split <;> simp_all [decide_eq_true_eq]

theorem window_spec (t : Slice Std.U8) :
    core.slice.Slice.get (core.slice.index.SliceIndexRangeUsizeSlice Std.U8) t
      { start := 4#usize, «end» := 8#usize } ⦃ o => ∀ s, o = some s → s.length = 4 ⦄ := by
  simp only [core.slice.Slice.get, core.slice.index.SliceIndexRangeUsizeSlice.get]
  split <;> simp_all [Slice.length, List.slice]; omega

theorem prefix_spec (t : Slice Std.U8) (len : Std.Usize) :
    core.slice.Slice.get (core.slice.index.SliceIndexRangeToUsizeSlice Std.U8) t { «end» := len }
      ⦃ o => ∀ s, o = some s → s.val = t.val.take len.val ∧ len.val ≤ t.length ⦄ := by
  simp only [core.slice.Slice.get, core.slice.index.SliceIndexRangeToUsizeSlice.get]
  split <;> simp_all [List.slice]

attribute [local step] u32_at_ok u64_at_ok

open security.tpm.transport.tpm2_table in
theorem decode_spec (t : Slice Std.U8) :
    decode t ⦃ r => ∀ tb, r = .Ok tb →
      ∃ len : Nat, 52 ≤ len ∧ len ≤ 4096 ∧ len ≤ t.length ∧
        ((t.val.take len).map (·.val)).sum % 256 = 0 ∧ (tb.log_area.isSome ↔ 76 ≤ len) ⦄ := by
  unfold decode
  step with window_spec as ⟨o, ho⟩
  have hm : core.option.Option.map_or decode.closure.Insts.CoreOpsFunctionFnOnceTupleSharedSliceU8Usize
      o 0#usize () ⦃ _ => True ⦄ := by
    cases o with
    | none => simp [core.option.Option.map_or]
    | some s => exact len_ok s (ho s rfl)
  step with hm as ⟨len⟩
  step with prefix_spec as ⟨o1, ho1⟩
  have hf : core.option.Option.filter decode.closure_1.Insts.CoreOpsFunctionFnOnceTupleSharedSharedSliceU8Bool
      o1 len ⦃ t1 => ∀ s, t1 = some s → o1 = some s ∧ 52 ≤ len.val ∧ len.val ≤ 4096 ⦄ := by
    cases o1 with
    | none => simp [core.option.Option.filter]
    | some s =>
      simp only [core.option.Option.filter]
      step with bounds_spec as ⟨b, hb⟩
      cases b <;> simp_all
  step with hf as ⟨t1, ht1⟩
  cases t1 with
  | none =>
    simp [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual]
  | some val =>
    obtain ⟨rfl, h52, h4096⟩ := ht1 val rfl
    obtain ⟨hv, hlt⟩ := ho1 val rfl
    simp only [core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok]
    step with decode_loop_spec as ⟨sum, hsum⟩
    have hl : val.length = len.val := by simp only [Slice.length] at hlt ⊢; simp only [hv, List.length_take]; omega
    split
    · simp
    · rename_i hs0
      have hz : sum.val = 0 := by simpa using hs0
      simp only [WITH_LOG, LOG_AT, PARAMETERS_AT, lift, bind_tc_ok]
      by_cases hw : 76 ≤ len.val
      · have hw' : len ≥ 76#usize := by scalar_tac
        simp only [hw', if_true]
        step with u32_at_ok
        step
        step with u64_at_ok
        simp only [bind_tc_ok, Option.isSome_some, if_true]
        step*
      · have hw' : ¬ len ≥ 76#usize := by scalar_tac
        simp only [hw', if_false, bind_tc_ok, Option.isSome_none, Bool.false_eq_true]
        step*

#print axioms decode_spec

end NonosExtraction.Tpm2Table
