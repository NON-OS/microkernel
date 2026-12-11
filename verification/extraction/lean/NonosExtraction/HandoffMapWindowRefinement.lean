/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where the memory map of the bootloader lies inside the handoff region, on the
extracted code of `src/boot/handoff/types/map_window.rs`.

The loader passes the memory map as an offset into the handoff region and an
entry count. The kernel reads every entry through the window `map_window`
returns, so a window that ran past the region would read whatever follows it
as memory descriptors. The theorem: a window `map_window` returns starts at a
nonzero, 8-byte aligned offset, holds between 1 and 65536 entries, ends
within the size of the region, and is placed at the region base plus the offset.
-/

import NonosExtraction.ModBootHandoffTypesMapWindow.Funs

open Aeneas Aeneas.Std Result
open nonos_m_boot_handoff_types_map_window

set_option linter.hashCommand false

namespace NonosExtraction.HandoffMapWindow

private theorem bind_ok {α β : Type} {m : Result α} {k : α → Result β} {v : β}
    (h : (m >>= k) = ok v) : ∃ a, m = ok a ∧ k a = ok v := by
  cases m with
  | ok a => exact ⟨a, rfl, h⟩
  | fail e => cases h
  | div => cases h

/-- **A returned map window is aligned, bounded, and inside the region.** -/
theorem map_window_inside (ptr : Std.U64) (entry_size count : Std.U32) (base size : Std.U64)
    (a : Std.U64) (n : Std.Usize)
    (h : boot.handoff.types.map_window.map_window ptr entry_size count base size =
      ok (some (a, n))) :
    ptr.val ≠ 0 ∧ ptr.val % 8 = 0 ∧ 1 ≤ count.val ∧ count.val ≤ 65536 ∧
      ptr.val + entry_size.val * count.val ≤ size.val ∧
      a.val = base.val + ptr.val ∧ n.val = count.val := by
  have hM : boot.handoff.types.map_window.MAX_MAP_ENTRIES = ok 65536#u32 := by
    unfold boot.handoff.types.map_window.MAX_MAP_ENTRIES
    show UScalar.shiftLeft_IScalar _ 16#i32 = _
    unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
    rfl
  unfold boot.handoff.types.map_window.map_window at h
  by_cases h0 : ptr = 0#u64
  · simp [h0] at h
  by_cases hc : count = 0#u32
  · simp [h0, hc] at h
  have h0' : ptr.val ≠ 0 := fun e => h0 (UScalar.eq_of_val_eq (by simpa using e))
  have hc' : count.val ≠ 0 := fun e => hc (UScalar.eq_of_val_eq (by simpa using e))
  simp only [h0, hc, if_false, hM, bind_tc_ok] at h
  split_ifs at h with hgt
  · simp at h
  have hle : count.val ≤ 65536 := by
    have := mt (UScalar.lt_equiv _ _).2 hgt; simpa using this
  simp only [core.num.U64.is_multiple_of, UScalar.is_multiple_of, bind_tc_ok] at h
  by_cases ha : ptr.val % 8 = 0
  swap
  · simp [ha] at h
  simp only [ha, show (8#u64 : Std.U64).val = 8 from rfl, beq_self_eq_true, if_true, lift,
    bind_tc_ok] at h
  obtain ⟨by1, hby, h⟩ := bind_ok h
  have hbv : by1.val = entry_size.val * count.val := by
    obtain ⟨z, hz, hzv⟩ := WP.spec_imp_exists (UScalar.mul_spec
      (x := UScalar.cast .U64 entry_size) (y := UScalar.cast .U64 count) (by scalar_tac))
    rw [hz, ok.injEq] at hby; subst hby; rw [hzv]; simp
  have s0 := U64.checked_add_bv_spec ptr by1
  cases he : U64.checked_add ptr by1 with
  | none => simp [he] at h
  | some e =>
    rw [he] at s0
    obtain ⟨-, hev, -⟩ := s0
    simp only [he] at h
    split_ifs at h with hs
    · obtain ⟨a1, ha1, h⟩ := bind_ok h
      simp only [ok.injEq, Option.some.injEq, Prod.mk.injEq] at h
      obtain ⟨h1, h2⟩ := h
      subst h1; subst h2
      have hadd := UScalar.add_equiv base ptr
      rw [ha1] at hadd
      simp only at hadd
      have hs' : e.val ≤ size.val := (UScalar.le_equiv _ _).1 hs
      refine ⟨h0', ha, by omega, hle, by omega, hadd.2.1, by simp [UScalarTy.numBits]⟩
    · simp at h

#print axioms NonosExtraction.HandoffMapWindow.map_window_inside

end NonosExtraction.HandoffMapWindow
