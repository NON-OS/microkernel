/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Whether an MMIO grant touches a forbidden range, on the extracted code of
`src/hardware/broker/mmio/forbidden.rs`.

The broker refuses an MMIO grant over RAM, the windows of the kernel and the
other ranges it lists as forbidden. The theorem: `touches start end forbidden`
is true exactly when `[start, end)` is not empty and shares at least one byte
with some nonempty forbidden range `[lo, hi)`. The extracted loop walks the
whole list, so no forbidden range is skipped. It never fails.
-/

import NonosExtraction.ModHardwareBrokerMmioForbidden.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_mmio_forbidden

set_option linter.hashCommand false

namespace NonosExtraction.MmioForbidden

/-- `[start, end)` shares a byte with the nonempty range `p`. -/
def Hits (start end1 : Nat) (p : Std.U64 × Std.U64) : Prop :=
  p.1.val < p.2.val ∧ start < p.2.val ∧ p.1.val < end1

instance (s e : Nat) (p : Std.U64 × Std.U64) : Decidable (Hits s e p) := by
  unfold Hits; infer_instance

theorem touches_loop_spec (start end1 : Std.U64) (f : Slice (Std.U64 × Std.U64))
    (i : Std.Usize) (hi : i.val ≤ f.val.length)
    (hnone : ∀ j, j < i.val → ∀ (hl : j < f.val.length), ¬ Hits start.val end1.val (f.val[j]'hl)) :
    hardware.broker.mmio.forbidden.touches_loop start end1 f i ⦃ r =>
      r = decide (∃ p ∈ f.val, Hits start.val end1.val p) ⦄ := by
  unfold hardware.broker.mmio.forbidden.touches_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Std.Usize) => f.val.length - st.val)
    (inv := fun (st : Std.Usize) => st.val ≤ f.val.length ∧
      ∀ j (hj : j < st.val) (hl : j < f.val.length), ¬ Hits start.val end1.val (f.val[j]'hl))
  · intro st ⟨hle, hn⟩
    unfold hardware.broker.mmio.forbidden.touches_loop.body
    by_cases hlt : st < Slice.len f
    · have hlt' : st.val < f.val.length := by
        have := (UScalar.lt_equiv st (Slice.len f)).1 hlt; simpa [Slice.len] using this
      have hidx : Slice.index_usize f st = ok (f.val[st.val]'hlt') := by
        simp [Slice.index_usize, hlt']
      obtain ⟨n, hn1, hnv⟩ := WP.spec_imp_exists
        (UScalar.add_spec (x := st) (y := 1#usize) (by
          have := f.property; rw [UScalar.max_USize_eq]; simp; omega))
      simp only [show (1#usize : Std.Usize).val = 1 from rfl] at hnv
      have step_inv : ¬ Hits start.val end1.val (f.val[st.val]'hlt') →
          (n.val ≤ f.val.length ∧
            ∀ j (hj : j < n.val) (hl : j < f.val.length), ¬ Hits start.val end1.val (f.val[j]'hl)) ∧
          f.val.length - n.val < f.val.length - st.val := by
        intro hh
        refine ⟨⟨by omega, fun j hj hl => ?_⟩, by omega⟩
        by_cases hjs : j < st.val
        · exact hn j hjs hl
        · have : j = st.val := by omega
          subst this; exact hh
      simp only [hlt, if_true, hidx, bind_tc_ok]
      have hmem : (f.val[st.val]'hlt') ∈ f.val := List.getElem_mem hlt'
      generalize (f.val[st.val]'hlt') = p at step_inv hmem ⊢
      obtain ⟨lo, hi⟩ := p
      show (if lo < hi then
          (if start < hi then
            (if lo < end1 then ok (ControlFlow.done true)
             else (do let i2 ← st + 1#usize; ok (ControlFlow.cont i2)))
           else (do let i2 ← st + 1#usize; ok (ControlFlow.cont i2)))
        else (do let i2 ← st + 1#usize; ok (ControlFlow.cont i2))) ⦃ _ ⦄
      by_cases c1 : lo < hi
      · by_cases c2 : start < hi
        · by_cases c3 : lo < end1
          · simp only [c1, c2, c3, if_true, WP.spec_ok]
            symm; apply decide_eq_true
            exact ⟨(lo, hi), hmem, (UScalar.lt_equiv _ _).1 c1, (UScalar.lt_equiv _ _).1 c2,
              (UScalar.lt_equiv _ _).1 c3⟩
          · simp only [c1, c2, c3, if_true, if_false]
            simp only [hn1, bind_tc_ok, WP.spec_ok]
            exact step_inv (fun h => c3 ((UScalar.lt_equiv _ _).2 h.2.2))
        · simp only [c1, c2, if_true, if_false]
          simp only [hn1, bind_tc_ok, WP.spec_ok]
          exact step_inv (fun h => c2 ((UScalar.lt_equiv _ _).2 h.2.1))
      · simp only [c1, if_false]
        simp only [hn1, bind_tc_ok, WP.spec_ok]
        exact step_inv (fun h => c1 ((UScalar.lt_equiv _ _).2 h.1))
    · have hend : st.val = f.val.length := by
        have := mt (UScalar.lt_equiv st (Slice.len f)).2 hlt; simp [Slice.len] at this; omega
      simp only [hlt, if_false]
      simp only [WP.spec_ok]
      symm; apply decide_eq_false
      rintro ⟨p, hp, hh⟩
      obtain ⟨j, hj, rfl⟩ := List.getElem_of_mem hp
      exact hn j (by omega) hj hh
  · exact ⟨hi, hnone⟩

/-- **A grant touches the forbidden list exactly when it overlaps an entry.** -/
theorem touches_is_overlap (start end1 : Std.U64) (f : Slice (Std.U64 × Std.U64)) :
    hardware.broker.mmio.forbidden.touches start end1 f =
      ok (decide (start.val < end1.val ∧ ∃ p ∈ f.val, Hits start.val end1.val p)) := by
  unfold hardware.broker.mmio.forbidden.touches
  by_cases h : start >= end1
  · have : ¬ start.val < end1.val := by
      have := (UScalar.le_equiv end1 start).1 h; omega
    simp [h, this]
  · have hlt : start.val < end1.val := by
      have := mt (UScalar.le_equiv end1 start).2 h; omega
    simp only [h, if_false]
    obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists
      (touches_loop_spec start end1 f 0#usize (by simp) (fun j hj => absurd hj (by simp)))
    rw [hr, hrv]
    simp [hlt]

#print axioms NonosExtraction.MmioForbidden.touches_loop_spec
#print axioms NonosExtraction.MmioForbidden.touches_is_overlap

end NonosExtraction.MmioForbidden
