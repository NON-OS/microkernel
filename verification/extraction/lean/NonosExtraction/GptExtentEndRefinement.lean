/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where a GPT extent ends, on the extracted code of
`src/hardware/block_device/gpt/places.rs`.

An extent is a first sector and a count, and every overlap test the layout
makes compares against its end. An end that wrapped past the top of the LBA
space would make a huge extent look small and let a foreign partition pass
the overlap test. The theorems: `end` is the first sector plus the count when
that fits in 64 bits, and when it does not the computation fails rather than
wrapping to a small number.
-/

import NonosExtraction.ModHardwareBlockDeviceGptLayout.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_block_device_gpt_layout

set_option linter.hashCommand false

namespace NonosExtraction.GptExtentEnd

/-- **The end is first plus count when it fits.** -/
theorem end_fits (e : hardware.block_device.gpt.places.Extent)
    (h : e.first.val + e.sectors.val < 2 ^ 64) :
    ∃ r, hardware.block_device.gpt.places.Extent.end e = ok r ∧
      r.val = e.first.val + e.sectors.val := by
  have := UScalar.add_equiv e.first e.sectors
  unfold hardware.block_device.gpt.places.Extent.end
  cases hc : e.first + e.sectors with
  | ok z => rw [hc] at this; exact ⟨z, rfl, this.2.1⟩
  | fail _ => rw [hc] at this; exact absurd (by simp [UScalar.inBounds, UScalarTy.numBits]; omega) this
  | div => rw [hc] at this; exact this.elim

/-- **An end past the top of the LBA space never wraps.** -/
theorem end_never_wraps (e : hardware.block_device.gpt.places.Extent)
    (h : 2 ^ 64 ≤ e.first.val + e.sectors.val) :
    ∀ r, hardware.block_device.gpt.places.Extent.end e ≠ ok r := by
  intro r hr
  have := UScalar.add_equiv e.first e.sectors
  unfold hardware.block_device.gpt.places.Extent.end at hr
  rw [hr] at this
  have := this.1; simp [UScalarTy.numBits] at this; omega

#print axioms NonosExtraction.GptExtentEnd.end_fits
#print axioms NonosExtraction.GptExtentEnd.end_never_wraps

end NonosExtraction.GptExtentEnd
