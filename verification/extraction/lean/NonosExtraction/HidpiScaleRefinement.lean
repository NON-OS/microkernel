/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The scale the console draws at, on the extracted code of
`src/kernel_core/init/framebuffer/hidpi.rs`.

The framebuffer console picks a whole-number scale from the panel resolution
and, when EDID gives one worth believing, its physical size. The theorems:
whenever the rule returns, the scale is 1 or 2, so the canvas is never
stretched past double or collapsed to nothing.
-/

import NonosExtraction.ModKernelCoreInitFramebufferHidpi.Funs

open Aeneas Aeneas.Std Result
open nonos_m_kernel_core_init_framebuffer_hidpi

set_option linter.hashCommand false

namespace NonosExtraction.HidpiScale

open kernel_core.init.framebuffer.hidpi

private theorem bind_ok {α β : Type} {m : Result α} {k : α → Result β} {v : β}
    (h : (m >>= k) = ok v) : ∃ a, m = ok a ∧ k a = ok v := by
  cases m with
  | ok a => exact ⟨a, rfl, h⟩
  | fail e => cases h
  | div => cases h

/-- **The scale is 1 or 2.** -/
theorem scale_is_one_or_two (width height : Std.U32) (mm : Option (Std.U32 × Std.U32))
    (r : Std.U32) (h : kernel_core.init.framebuffer.hidpi.hidpi_scale width height mm = ok r) : r = 1#u32 ∨ r = 2#u32 := by
  unfold kernel_core.init.framebuffer.hidpi.hidpi_scale at h
  obtain ⟨o, -, h⟩ := bind_ok h
  cases o with
  | none =>
    simp only at h
    unfold scale_for at h
    split_ifs at h <;> simp_all
  | some p =>
    obtain ⟨wm, hm⟩ := p
    simp only at h
    iterate 16 (all_goals (try (first | (rcases bind_ok h with ⟨_, -, h⟩) | (split_ifs at h))))
    all_goals (simp only [ok.injEq] at h; subst h; simp)

#print axioms NonosExtraction.HidpiScale.scale_is_one_or_two

end NonosExtraction.HidpiScale
