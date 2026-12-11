/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which MSI vectors stay open when the broker binds a capsule interrupt, on the
extracted code of `src/hardware/broker/irq/bind/msi_layout.rs`.

A function with per-vector masking can raise up to 2^MMC vectors, MMC being the
three-bit Multiple Message Capable field. The broker binds one vector, so it
masks the rest. The theorem: `open_first` sets the mask bit of every vector the
function can raise except vector 0, and no bit beyond them (all 32 when the
field names 32 or more), so exactly one vector stays open. It never fails.
-/

import NonosExtraction.BindMsiLayout
import NonosExtraction.Bits
import Mathlib.Tactic.IntervalCases

open Aeneas Aeneas.Std Result
open nonos_x_bind_msi_layout

set_option linter.hashCommand false

namespace NonosExtraction.MsiOpenFirst

/-- **Every vector but the first is masked.** -/
theorem open_first_masks_all_but_vector_zero (mmc : Std.U8) :
    ∃ r, msi_layout.open_first mmc = ok r ∧
      r.val = 2 ^ (min (2 ^ (mmc.val % 8)) 32) - 2 := by
  have hj : (mmc &&& 7#u8).val = mmc.val % 8 := Bits.land_low_mask mmc _ 3 rfl
  have hlt : mmc.val % 8 < 8 := Nat.mod_lt _ (by decide)
  unfold msi_layout.open_first
  simp only [lift, bind_tc_ok]
  generalize hk : mmc.val % 8 = k at hj hlt ⊢
  have e : mmc &&& 7#u8 = ⟨BitVec.ofNat 8 k⟩ := by
    apply UScalar.eq_of_val_eq; rw [hj]
    show k = (BitVec.ofNat 8 k).toNat
    rw [BitVec.toNat_ofNat]; omega
  rw [e]
  interval_cases k <;> exact ⟨_, rfl, rfl⟩

#print axioms NonosExtraction.MsiOpenFirst.open_first_masks_all_but_vector_zero

end NonosExtraction.MsiOpenFirst
