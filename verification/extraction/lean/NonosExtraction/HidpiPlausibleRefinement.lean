/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which EDID panel sizes the console believes, on the extracted code of
`src/kernel_core/init/framebuffer/hidpi.rs`.

The size fields of EDID are sometimes an aspect ratio rather than a size, and the
the scale of console is computed from them. The theorems: no size is believed when
EDID gave none; and a size is believed exactly when it is at least 100 mm wide
and 50 mm tall and is none of the four aspect ratios projectors and TVs put
there (160x90, 160x100, 1600x900, 1600x1000), in which case it is EDID.
-/

import NonosExtraction.ModKernelCoreInitFramebufferHidpi.Funs

open Aeneas Aeneas.Std Result
open nonos_m_kernel_core_init_framebuffer_hidpi

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction.HidpiPlausible

theorem none_is_none :
    kernel_core.init.framebuffer.hidpi.plausible_mm none = ok none := by
  simp [kernel_core.init.framebuffer.hidpi.plausible_mm,
    core.option.Option.Insts.CoreOpsTry_traitTry.branch,
    core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual]

/-- **A size is believed exactly when it is large enough and not an aspect ratio.** -/
theorem believed_iff (w h : Std.U32) :
    kernel_core.init.framebuffer.hidpi.plausible_mm (some (w, h)) =
      ok (if 100 ≤ w.val ∧ 50 ≤ h.val ∧
          ¬ ((w.val = 160 ∧ h.val = 90) ∨ (w.val = 160 ∧ h.val = 100) ∨
             (w.val = 1600 ∧ h.val = 900) ∨ (w.val = 1600 ∧ h.val = 1000))
        then some (w, h) else none) := by
  simp [kernel_core.init.framebuffer.hidpi.plausible_mm,
    core.option.Option.Insts.CoreOpsTry_traitTry.branch]
  have w1 : (160#32#uscalar : Std.U32).val = 160 := rfl
  have w2 : (1600#32#uscalar : Std.U32).val = 1600 := rfl
  have w3 : (90#32#uscalar : Std.U32).val = 90 := rfl
  have w4 : (100#32#uscalar : Std.U32).val = 100 := rfl
  have w5 : (900#32#uscalar : Std.U32).val = 900 := rfl
  have w6 : (1000#32#uscalar : Std.U32).val = 1000 := rfl
  by_cases h1 : w.val < 100 <;> by_cases h2 : h.val < 50 <;> simp [h1, h2]
  all_goals
    split <;> (try split) <;> simp_all

#print axioms NonosExtraction.HidpiPlausible.none_is_none
#print axioms NonosExtraction.HidpiPlausible.believed_iff

end NonosExtraction.HidpiPlausible
