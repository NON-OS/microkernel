/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which PCI functions sit behind an external port, on the extracted code of
`src/hardware/broker/external_range.rs`.

A device on a hot-pluggable external port (Thunderbolt, USB4) is one anyone
with physical access can attach, so the broker confines everything behind such
a port. `behind` is the test it uses. The theorem: a function is behind the
port exactly when it is on the segment of the port and is either the port itself or
on a bus inside the port secondary-to-subordinate range, so no function on
those buses escapes the test and none outside them is caught by it.
-/

import NonosExtraction.ModHardwareBrokerExternalRange.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_external_range

set_option linter.hashCommand false

namespace NonosExtraction.ExternalRangeBehind

open hardware.broker.external_range

/-- **Behind the port is the port, or a bus in its range, on its segment.** -/
theorem behind_iff (r : ExternalRange) (seg : Std.U16) (bdf : Std.U8 × Std.U8 × Std.U8) :
    hardware.broker.external_range.behind r seg bdf = ok (decide (seg = r.segment ∧
      (bdf = r.port ∨ (r.secondary.val ≤ bdf.1.val ∧ bdf.1.val ≤ r.subordinate.val)))) := by
  obtain ⟨b, d, f⟩ := bdf
  obtain ⟨segment, ⟨pb, pd, pf⟩, sec, sub, dma⟩ := r
  unfold hardware.broker.external_range.behind
  by_cases hs : seg = segment
  · simp only [hs, if_true, TupleVUT.Insts.CoreCmpPartialEqTupleVUT.eq,
      core.ops.range.RangeInclusive.new, core.ops.range.RangeInclusive.contains]
    by_cases e1 : b = pb <;> by_cases e2 : d = pd <;> by_cases e3 : f = pf <;>
      (simp [e1, e2, e3, core.cmp.impls.PartialOrdU8.le]; try (split <;> simp_all))
  · simp [hs]

#print axioms NonosExtraction.ExternalRangeBehind.behind_iff

end NonosExtraction.ExternalRangeBehind
