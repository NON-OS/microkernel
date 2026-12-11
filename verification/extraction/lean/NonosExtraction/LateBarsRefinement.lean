/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Whether a device still has a BAR the firmware left unplaced, on the extracted
code of `src/hardware/broker/acpi/late_bars.rs`.

The theorem: `unassigned` is true exactly when some BAR has a nonzero size and
a zero base, read over the whole list with the `Iterator::any` defined in
`NonosExtraction.Std.External`. A BAR of size zero is not a BAR and never
counts. It never fails.
-/

import NonosExtraction.ModHardwareBrokerAcpiLateBars.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_acpi_late_bars

set_option linter.hashCommand false

namespace NonosExtraction.LateBars

/-- A BAR with a size and no base. -/
def Unplaced (p : Std.U64 × Std.U64) : Prop := p.1.val ≠ 0 ∧ p.2.val = 0

instance (p : Std.U64 × Std.U64) : Decidable (Unplaced p) := by unfold Unplaced; infer_instance

private theorem closure_unplaced (c : hardware.broker.acpi.late_bars.unassigned.closure)
    (p : Std.U64 × Std.U64) :
    hardware.broker.acpi.late_bars.unassigned.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool.call_mut
      c p = ok (decide (Unplaced p), c) := by
  obtain ⟨size, base⟩ := p
  unfold hardware.broker.acpi.late_bars.unassigned.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool.call_mut
  have e0 : ∀ x : Std.U64, (x = 0#u64) ↔ x.val = 0 :=
    fun x => ⟨fun h => by rw [h]; rfl, fun h => UScalar.eq_of_val_eq (by rw [h]; rfl)⟩
  by_cases hs : size = 0#u64
  · have : size.val = 0 := (e0 size).1 hs
    simp [hs, Unplaced]
  · have : size.val ≠ 0 := fun h => hs ((e0 size).2 h)
    simp [Unplaced, this, e0]

private theorem any_unplaced (c : hardware.broker.acpi.late_bars.unassigned.closure) :
    ∀ (xs : List (Std.U64 × Std.U64)) (i : Nat), ∃ j,
      NonosExtraction.Std.iterAny
          hardware.broker.acpi.late_bars.unassigned.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool
          xs c i =
        ok (decide (∃ p ∈ xs, Unplaced p), j)
  | [], i => ⟨i, by simp [NonosExtraction.Std.iterAny]⟩
  | x :: xs, i => by
    simp only [NonosExtraction.Std.iterAny, closure_unplaced, bind_tc_ok]
    by_cases hx : Unplaced x
    · have : ∃ p ∈ x :: xs, Unplaced p := ⟨x, List.mem_cons_self, hx⟩
      rw [decide_eq_true hx, decide_eq_true this]
      exact ⟨i + 1, rfl⟩
    · obtain ⟨j, hj⟩ := any_unplaced c xs (i + 1)
      have : (∃ p ∈ x :: xs, Unplaced p) ↔ ∃ p ∈ xs, Unplaced p := by simp [hx]
      rw [decide_eq_false hx, show decide (∃ p ∈ x :: xs, Unplaced p) =
        decide (∃ p ∈ xs, Unplaced p) from by simp only [this]]
      exact ⟨j, hj⟩

/-- **A device has an unplaced BAR exactly when one has a size and no base.** -/
theorem unassigned_is_some_unplaced (bars : Slice (Std.U64 × Std.U64)) :
    hardware.broker.acpi.late_bars.unassigned bars = ok (decide (∃ p ∈ bars.val, Unplaced p)) := by
  obtain ⟨j, hj⟩ := any_unplaced () bars.val 0
  unfold hardware.broker.acpi.late_bars.unassigned
  simp only [core.slice.Slice.iter, bind_tc_ok,
    core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.any, List.drop_zero, hj]
  rfl

#print axioms NonosExtraction.LateBars.unassigned_is_some_unplaced

end NonosExtraction.LateBars
