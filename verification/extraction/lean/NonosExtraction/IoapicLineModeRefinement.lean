/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How an I/O APIC line is triggered, on the extracted code of
`src/arch/x86_64/interrupt/ioapic/ops_route/line_mode.rs`.

The theorems give the order `line_mode` reads its sources in:

- a mode the device description of the firmware gives wins over everything;
- failing that, the interrupt source override of the MADT for the line;
- failing both, an ISA line (below 16) is edge-triggered, active high, and any
  other line level-triggered, active low, as PCI wires them.
It never fails.
-/

import NonosExtraction.ModArchX8664InterruptIoapicOpsRouteLineMode.Funs

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_interrupt_ioapic_ops_route_line_mode

set_option linter.hashCommand false

namespace NonosExtraction.IoapicLineMode

/-- **A described mode wins.** -/
theorem described_wins (gsi : Std.U32) (iso : Option (Bool × Bool)) (level low : Bool) :
    arch.x86_64.interrupt.ioapic.ops_route.line_mode.line_mode gsi iso (some (level, low)) =
      ok { level := level, active_low := low } := rfl

/-- **Then the source override.** -/
theorem override_next (gsi : Std.U32) (level low : Bool) :
    arch.x86_64.interrupt.ioapic.ops_route.line_mode.line_mode gsi (some (level, low)) none =
      ok { level := level, active_low := low } := rfl

/-- **Then ISA lines are edge, active high; the rest level, active low.** -/
theorem default_by_line (gsi : Std.U32) :
    arch.x86_64.interrupt.ioapic.ops_route.line_mode.line_mode gsi none none =
      ok (if gsi.val < 16 then { level := false, active_low := false }
          else { level := true, active_low := true }) := by
  have hisa : arch.x86_64.interrupt.ioapic.ops_route.line_mode.ISA_LINES.val = 16 := by
    unfold arch.x86_64.interrupt.ioapic.ops_route.line_mode.ISA_LINES; rfl
  unfold arch.x86_64.interrupt.ioapic.ops_route.line_mode.line_mode
  by_cases h : gsi.val < 16
  · have : ¬ gsi ≥ arch.x86_64.interrupt.ioapic.ops_route.line_mode.ISA_LINES := by
      rw [ge_iff_le, UScalar.le_equiv, hisa]; omega
    simp only [this, if_false, h, if_true]
  · have : gsi ≥ arch.x86_64.interrupt.ioapic.ops_route.line_mode.ISA_LINES := by
      rw [ge_iff_le, UScalar.le_equiv, hisa]; omega
    simp only [this, if_true, h, if_false]

#print axioms NonosExtraction.IoapicLineMode.described_wins
#print axioms NonosExtraction.IoapicLineMode.override_next
#print axioms NonosExtraction.IoapicLineMode.default_by_line

end NonosExtraction.IoapicLineMode
