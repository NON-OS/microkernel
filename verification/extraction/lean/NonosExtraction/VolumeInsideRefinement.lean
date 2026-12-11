/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Who may use an open volume, on the extracted code of
`src/hardware/block_device/volume_rule.rs`.

The volume table keeps one slot per thread let in, 0 marking a free slot.
`inside` is the check every volume call makes. The theorem: it holds exactly
when the thread id is not 0 and is in a slot, so an empty slot never admits
anyone, thread 0 included. It never fails.
-/

import NonosExtraction.ModHardwareBlockDeviceVolumeRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_block_device_volume_rule

set_option linter.hashCommand false

namespace NonosExtraction.VolumeInside

private theorem any_eq (x : Std.U32) (l : List Std.U32) :
    List.anyM (liftFun2 core.cmp.impls.PartialEqU32.eq x) l = ok (decide (x ∈ l)) := by
  induction l with
  | nil => rfl
  | cons y t ih =>
    simp only [List.anyM, liftFun2, core.cmp.impls.PartialEqU32.eq, bind_tc_ok]
    by_cases h : x = y
    · subst h; simp; rfl
    · simp [h, ih]

/-- **A thread is inside exactly when it is a nonzero id in a slot.** -/
theorem inside_is_membership (slots : Slice Std.U32) (tid : Std.U32) :
    hardware.block_device.volume_rule.inside slots tid =
      ok (decide (tid.val ≠ 0 ∧ tid ∈ slots.val)) := by
  unfold hardware.block_device.volume_rule.inside
  by_cases h0 : tid = 0#u32
  · have : tid.val = 0 := by rw [h0]; rfl
    simp [h0]
  · have : tid.val ≠ 0 := fun e => h0 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    simp only [bne_iff_ne, ne_eq, h0, not_false_eq_true, if_true, core.slice.Slice.contains]
    rw [any_eq]
    simp [this]

#print axioms NonosExtraction.VolumeInside.inside_is_membership

end NonosExtraction.VolumeInside
