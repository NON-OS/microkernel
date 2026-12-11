/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**The boot census rule rows never fail.** `from_table`, `acpi_row` and
`battery` return on every input (`from_table_ok`, `acpi_row_ok`,
`battery_ok`); `battery` reads the tables through `Option::unwrap_or_default`,
which the shared library now defines. `display`, and through it `census`,
compare `Seen` with the derived `!=`, which Aeneas leaves as an opaque
declaration, so no theorem over them meets the standard-axioms rule.
-/

import NonosExtraction.ModHardwareBootCensusRule.Funs
import NonosExtraction.Std.Tactic
import NonosExtraction.ModHardwareBootCensusRule.Refinement

open Aeneas Aeneas.Std Result
open nonos_m_hardware_boot_census_rule

set_option linter.hashCommand false

namespace NonosExtraction.BootCensusRule

open hardware.boot_census.rule

@[step] theorem row_ok (k : Class) (e u : Std.U8) (s : Seen) (w : Option Why) :
    row k e u s w ⦃ _ => True ⦄ := by
  simp [row]

@[step] theorem seen_eq_ok (a b : Seen) : Seen.Insts.CoreCmpPartialEqSeen.eq a b ⦃ _ => True ⦄ :=
  NonosExtraction.ModHardwareBootCensusRuleRefinement.hardware_boot_census_rule_Seen_Insts_CoreCmpPartialEqSeen_eq_never_fails a b

theorem from_table_ok (k : Class) (c : Count) (none : Why) :
    from_table k c none ⦃ _ => True ⦄ := by
  unfold from_table
  repeat' split
  all_goals simp [row]

theorem acpi_row_ok (f : Facts) (k : Class) (declared : Bool) (up : Seen × Option Why) :
    acpi_row f k declared up ⦃ _ => True ⦄ := by
  unfold acpi_row
  repeat' split
  all_goals (try obtain ⟨s, o⟩ := up)
  all_goals step*
  all_goals simp [lift, row]

theorem declared_default_ok : Declared.Insts.CoreDefaultDefault.default ⦃ _ => True ⦄ := by
  unfold Declared.Insts.CoreDefaultDefault.default
  simp [core.default.DefaultBool.default]

theorem battery_ok (f : Facts) : battery f ⦃ _ => True ⦄ := by
  unfold battery
  step with core.option.Option.unwrap_or_default_spec Declared.Insts.CoreDefaultDefault f.acpi
    declared_default_ok
  step*
  exact acpi_row_ok f Class.Battery d.battery p

#print axioms from_table_ok
#print axioms acpi_row_ok
#print axioms battery_ok

end NonosExtraction.BootCensusRule
