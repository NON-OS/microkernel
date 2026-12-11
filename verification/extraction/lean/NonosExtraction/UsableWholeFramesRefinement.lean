/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How many bytes of whole frames a usable run gives, on the extracted code of
`src/memory/phys/usable_span.rs`.

The boot path counts the RAM of the machine as the bytes of whole 4 KiB frames the
usable regions cover inside the span of the frame allocator; a frame a region covers
only in part is not counted. The theorem: for a span below the top 4 KiB of the
address space, `whole_frames from to start end` is the run `[from, to)` cut to
the span, its start rounded up and its end rounded down to a frame, and zero
when that leaves no whole frame. The count is always whole frames. It never
fails.
-/

import NonosExtraction.ModMemoryPhysUsableSpan.Funs

open Aeneas Aeneas.Std Result
open nonos_m_memory_phys_usable_span

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction.UsableWholeFrames

private theorem page : memory.phys.constants.pages.PAGE_SIZE_U64 = ok 4096#u64 := by
  unfold memory.phys.constants.pages.PAGE_SIZE_U64 memory.phys.constants.pages.PAGE_SIZE
  congr 1; apply UScalar.eq_of_val_eq
  rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt; decide

private theorem max64 : UScalar.max .U64 = 18446744073709551615 := by
  rw [UScalar.max_UScalarTy_U64_eq, U64.max_eq]

private theorem align_down_spec (v : Std.U64) :
    ∃ r, memory.phys.constants.helpers.align_down v 4096#u64 = ok r ∧ r.val = v.val / 4096 * 4096 := by
  have hz : (4096#u64 : Std.U64) ≠ 0#u64 := fun e => by
    have := congrArg UScalar.val e; simp at this
  have h64 : v.val < 2 ^ 64 := v.bv.isLt
  unfold memory.phys.constants.helpers.align_down
  obtain ⟨q, hq, hqv⟩ := UScalar.div_spec v (y := 4096#u64) (by decide)
  simp only [show (4096#u64 : Std.U64).val = 4096 from rfl] at hqv
  obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists (UScalar.mul_spec (x := q) (y := 4096#u64) (by
    rw [max64, hqv]; show v.val / 4096 * 4096 ≤ _
    have := Nat.div_mul_le_self v.val 4096; omega))
  simp only [show (4096#u64 : Std.U64).val = 4096 from rfl, hqv] at hrv
  exact ⟨r, by simp only [hz, if_false, hq, bind_tc_ok]; exact hr, hrv⟩

private theorem align_up_spec (v : Std.U64) (h : v.val + 4096 ≤ 18446744073709551615) :
    ∃ r, memory.phys.constants.helpers.align_up v 4096#u64 = ok r ∧
      r.val = (v.val + 4095) / 4096 * 4096 := by
  unfold memory.phys.constants.helpers.align_up
  obtain ⟨q, hq, hqv⟩ := UScalar.div_spec v (y := 4096#u64) (by decide)
  simp only [show (4096#u64 : Std.U64).val = 4096 from rfl] at hqv
  obtain ⟨m, hm, hmv⟩ := WP.spec_imp_exists (UScalar.mul_spec (x := q) (y := 4096#u64) (by
    rw [max64, hqv]; show v.val / 4096 * 4096 ≤ _
    have : v.val / 4096 * 4096 ≤ v.val := Nat.div_mul_le_self _ _; omega))
  simp only [show (4096#u64 : Std.U64).val = 4096 from rfl, hqv] at hmv
  have hz : (4096#u64 : Std.U64) ≠ 0#u64 := fun e => by
    have := congrArg UScalar.val e; simp at this
  simp only [hz, if_false, hq, hm, bind_tc_ok]
  by_cases he : m = v
  · rw [if_pos he]
    refine ⟨v, rfl, ?_⟩
    have : v.val % 4096 = 0 := by
      have := congrArg UScalar.val he; rw [hmv] at this
      have := Nat.div_add_mod v.val 4096; omega
    omega
  · rw [if_neg he]
    have hne : v.val % 4096 ≠ 0 := fun e => he (UScalar.eq_of_val_eq (by
      rw [hmv]; have := Nat.div_add_mod v.val 4096; omega))
    obtain ⟨q1, hq1, hq1v⟩ := WP.spec_imp_exists (UScalar.add_spec (x := q) (y := 1#u64) (by
      rw [max64, hqv]; simp; omega))
    simp only [show (1#u64 : Std.U64).val = 1 from rfl, hqv] at hq1v
    obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists (UScalar.mul_spec (x := q1) (y := 4096#u64) (by
      rw [max64, hq1v]; show (v.val / 4096 + 1) * 4096 ≤ _
      have := Nat.div_mul_le_self v.val 4096; omega))
    simp only [show (4096#u64 : Std.U64).val = 4096 from rfl, hq1v] at hrv
    refine ⟨r, by rw [hq1]; simp only [bind_tc_ok]; exact hr, ?_⟩
    rw [hrv]
    have := Nat.div_add_mod v.val 4096
    have h4 : (v.val + 4095) / 4096 = v.val / 4096 + 1 := by omega
    rw [h4]

private theorem min_val (x y : Std.U64) :
    (core.cmp.impls.OrdU64.min x y).val = min x.val y.val := by
  simp only [core.cmp.impls.OrdU64.min]
  split <;> rename_i h <;> simp only [UScalar.lt_equiv] at h <;> omega

private theorem max_val (x y : Std.U64) :
    (core.cmp.impls.OrdU64.max x y).val = max x.val y.val := by
  simp only [core.cmp.impls.OrdU64.max]
  split <;> rename_i h <;> simp only [UScalar.lt_equiv] at h <;> omega

private theorem sat_sub (x y : Std.U64) :
    (core.num.U64.saturating_sub x y).val = x.val - y.val := by
  show (BitVec.ofNat _ (Max.max 0 (x.val - y.val))).toNat = _
  rw [BitVec.toNat_ofNat, Nat.max_def]
  simp only [Nat.zero_le, if_true]
  have := x.bv.isLt
  exact Nat.mod_eq_of_lt (lt_of_le_of_lt (Nat.sub_le _ _) this)

/-- **The whole frames of the run inside the span.** -/
theorem whole_frames_counts (from1 to1 start end1 : Std.U64)
    (he : end1.val + 4096 ≤ 18446744073709551615) :
    ∃ r, memory.phys.usable_span.whole_frames from1 to1 start end1 = ok r ∧
      r.val = min to1.val end1.val / 4096 * 4096 -
        (min (max from1.val start.val) end1.val + 4095) / 4096 * 4096 ∧
      r.val % 4096 = 0 := by
  set lo := core.cmp.impls.OrdU64.min (core.cmp.impls.OrdU64.max from1 start) end1 with hlo
  have hlov : lo.val = min (max from1.val start.val) end1.val := by rw [hlo, min_val, max_val]
  obtain ⟨f, hf, hfv⟩ := align_up_spec lo (by rw [hlov]; omega)
  set hi := core.cmp.impls.OrdU64.min to1 end1 with hhi
  have hhiv : hi.val = min to1.val end1.val := by rw [hhi, min_val]
  obtain ⟨l, hl, hlv⟩ := align_down_spec hi
  refine ⟨core.num.U64.saturating_sub l f, ?_, ?_, ?_⟩
  · unfold memory.phys.usable_span.whole_frames
    simp only [lift, bind_tc_ok, page, ← hlo, ← hhi, hf, hl]
  · rw [sat_sub, hlv, hfv, hlov, hhiv]
  · rw [sat_sub, hlv, hfv, ← Nat.sub_mul]; exact Nat.mul_mod_left _ _

#print axioms NonosExtraction.UsableWholeFrames.whole_frames_counts

end NonosExtraction.UsableWholeFrames
