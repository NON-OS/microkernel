/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which interrupt lines a legacy IDE controller owns, on the extracted code of
`src/hardware/broker/pio/fixed_line.rs`.

A channel of a PCI IDE controller in compatibility mode is wired to a fixed ISA
line: the primary to IRQ 14, the secondary to IRQ 15. The theorem: `owns_line`
is true exactly for IRQ 14 when the primary channel is fixed and IRQ 15 when
the secondary is, and for no other line, so a grant for an IDE controller
never reaches another device interrupt. It never fails.
-/

import NonosExtraction.PioFixedLine

open Aeneas Aeneas.Std Result
open nonos_x_pio_fixed_line

set_option linter.hashCommand false

namespace NonosExtraction.PioOwnsLine

/-- **Only the fixed channels' lines, 14 and 15.** -/
theorem owns_line_is_the_rule (primary secondary : Bool) (irq : Std.U32) :
    fixed_line.owns_line primary secondary irq =
      ok (decide ((primary = true ∧ irq.val = 14) ∨ (secondary = true ∧ irq.val = 15))) := by
  have e14 : ∀ x : Std.U32, (x = fixed_line.PRIMARY_IRQ) ↔ x.val = 14 := fun x => by
    unfold fixed_line.PRIMARY_IRQ
    exact ⟨fun h => by rw [h]; rfl, fun h => UScalar.eq_of_val_eq (by rw [h]; rfl)⟩
  have e15 : ∀ x : Std.U32, (x = fixed_line.SECONDARY_IRQ) ↔ x.val = 15 := fun x => by
    unfold fixed_line.SECONDARY_IRQ
    exact ⟨fun h => by rw [h]; rfl, fun h => UScalar.eq_of_val_eq (by rw [h]; rfl)⟩
  unfold fixed_line.owns_line
  by_cases h14 : irq.val = 14 <;> by_cases h15 : irq.val = 15 <;>
    cases primary <;> cases secondary <;> simp [e14, e15, h14, h15]

#print axioms NonosExtraction.PioOwnsLine.owns_line_is_the_rule

end NonosExtraction.PioOwnsLine
