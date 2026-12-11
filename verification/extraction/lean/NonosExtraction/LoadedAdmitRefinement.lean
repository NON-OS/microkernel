/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How the list of ACPI tables loaded at runtime grows, on the extracted code of
`src/hardware/broker/acpi/loaded_rule.rs`.

Every table firmware loads after boot is measured and recorded, so a
capsule loading tables without end could exhaust kernel memory. The
theorems: `admit` either appends exactly the one record, and only while the
list is shorter than its bound, or leaves the list as it was; so a list that
starts within the bound stays within it.
-/

import NonosExtraction.ModHardwareBrokerAcpiLoadedRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_acpi_loaded_rule

set_option linter.hashCommand false

namespace NonosExtraction.LoadedAdmit

/-- **A record is appended only below the bound; otherwise nothing changes.** -/
theorem admit_appends_or_keeps (list : alloc.vec.Vec hardware.broker.acpi.table_measure.Measured)
    (m : hardware.broker.acpi.table_measure.Measured) (max : Std.Usize)
    (r : hardware.broker.acpi.loaded_rule.Admit)
    (l : alloc.vec.Vec hardware.broker.acpi.table_measure.Measured)
    (h : hardware.broker.acpi.loaded_rule.admit list m max = ok (r, l)) :
    (r = .Added ∧ list.val.length < max.val ∧ l.val = list.val ++ [m]) ∨
      (r ≠ .Added ∧ l = list) := by
  unfold hardware.broker.acpi.loaded_rule.admit at h
  cases hc : core.slice.Slice.contains
      hardware.broker.acpi.table_measure.Measured.Insts.CoreCmpPartialEqMeasured
      (alloc.vec.Vec.deref list) m with
  | fail e => simp [hc] at h
  | div => simp [hc] at h
  | ok b =>
    simp only [hc, bind_tc_ok] at h
    cases b
    · simp only [Bool.false_eq_true, if_false] at h
      split_ifs at h with hm
      · simp only [ok.injEq, Prod.mk.injEq] at h
        exact Or.inr ⟨by rw [← h.1]; simp, h.2.symm⟩
      · have hlt : list.val.length < max.val := by
          have := mt (UScalar.le_equiv _ _).2 hm
          simp [alloc.vec.Vec.len] at this; omega
        unfold alloc.vec.Vec.push at h
        by_cases hp : (decide (list.val.length + 1 ≤ U32.max) ||
            decide (list.val.length + 1 ≤ Usize.max)) = true
        · simp only [hp, _root_.dite_true, bind_tc_ok, ok.injEq, Prod.mk.injEq] at h
          obtain ⟨h1, h2⟩ := h
          refine Or.inl ⟨h1.symm, hlt, ?_⟩
          rw [← h2]; simp
        · simp only [hp] at h; simp at h
    · simp only [if_true, ok.injEq, Prod.mk.injEq] at h
      exact Or.inr ⟨by rw [← h.1]; simp, h.2.symm⟩

/-- **A list that starts within its bound stays within it.** -/
theorem admit_bounded (list : alloc.vec.Vec hardware.broker.acpi.table_measure.Measured)
    (m : hardware.broker.acpi.table_measure.Measured) (max : Std.Usize)
    (r : hardware.broker.acpi.loaded_rule.Admit)
    (l : alloc.vec.Vec hardware.broker.acpi.table_measure.Measured)
    (hb : list.val.length ≤ max.val)
    (h : hardware.broker.acpi.loaded_rule.admit list m max = ok (r, l)) :
    l.val.length ≤ max.val := by
  rcases admit_appends_or_keeps list m max r l h with ⟨-, hlt, hl⟩ | ⟨-, rfl⟩
  · rw [hl, List.length_append]; simp; omega
  · exact hb

#print axioms NonosExtraction.LoadedAdmit.admit_appends_or_keeps
#print axioms NonosExtraction.LoadedAdmit.admit_bounded

end NonosExtraction.LoadedAdmit
