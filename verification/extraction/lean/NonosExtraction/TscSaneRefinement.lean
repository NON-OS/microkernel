/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which calibrated TSC frequencies the local APIC calibration keeps, on the
extracted code of `src/sys/apic/local_calibrate/sane.rs`.

A calibration against a timer that misbehaved can produce any number, and every
timeout derived from it would be wrong. The theorem: `sane` keeps a frequency
exactly when it lies between 300 MHz and 6 GHz, inclusive, and gives none
otherwise, so the caller falls back. `RangeInclusive` `contains` and
`bool::then_some` are the definitions in `NonosExtraction.Std.External`. It
never fails.
-/

import NonosExtraction.ModSysApicLocalCalibrateSane.Funs

open Aeneas Aeneas.Std Result
open nonos_m_sys_apic_local_calibrate_sane

set_option linter.hashCommand false

namespace NonosExtraction.TscSane

/-- **A frequency is kept exactly between 300 MHz and 6 GHz.** -/
theorem sane_is_the_band (hz : Std.U64) :
    sys.apic.local_calibrate.sane.sane hz =
      ok (if 300000000 ≤ hz.val ∧ hz.val ≤ 6000000000 then some hz else none) := by
  have hmin : sys.apic.local_calibrate.consts.TSC_HZ_MIN.val = 300000000 := by
    unfold sys.apic.local_calibrate.consts.TSC_HZ_MIN; rfl
  have hmax : sys.apic.local_calibrate.consts.TSC_HZ_MAX.val = 6000000000 := by
    unfold sys.apic.local_calibrate.consts.TSC_HZ_MAX; rfl
  unfold sys.apic.local_calibrate.sane.sane
  simp only [core.ops.range.RangeInclusive.new, core.ops.range.RangeInclusive.contains,
    core.bool.Bool.then_some, liftFun2, core.cmp.impls.PartialOrdU64.le, bind_tc_ok,
    Bool.false_eq_true, if_false, hmin, hmax]
  by_cases h1 : 300000000 ≤ hz.val <;> by_cases h2 : hz.val ≤ 6000000000 <;> simp [h1, h2]

#print axioms NonosExtraction.TscSane.sane_is_the_band

end NonosExtraction.TscSane
