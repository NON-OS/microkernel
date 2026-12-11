/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Whether the caller is the process that holds an ACPI object, on the extracted
code of `src/hardware/broker/acpi/same_group.rs`.

A thread asks on behalf of its thread group, so the broker compares groups,
not pids. Pid 0 is the placeholder of the kernel and never a caller, and a
group lookup that answers 0 means none. The theorems: `same_holder` refuses
an asker of 0 whatever the lookup says; otherwise, for a lookup `g` that
always answers, it holds exactly when holder and asker map to the same group,
where a process with no group, or group 0, is its own group.
-/

import NonosExtraction.ModHardwareBrokerAcpiSameGroup.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_acpi_same_group

set_option linter.hashCommand false

namespace NonosExtraction.SameHolder

/-- The group a pid acts for: the answer of the lookup when it is a nonzero group,
    else the pid itself. -/
def groupOf (g : Std.U32 → Option Std.U32) (pid : Std.U32) : Std.U32 :=
  match g pid with
  | some x => if x != 0#u32 then x else pid
  | none => pid

/-- **Pid 0 is never the holder.** -/
theorem same_holder_zero {T0 : Type} (fi : core.ops.function.Fn T0 Std.U32 (Option Std.U32))
    (ci : core.marker.Copy T0) (holder : Std.U32) (f : T0) :
    hardware.broker.acpi.same_group.same_holder fi ci holder 0#u32 f = ok false := by
  unfold hardware.broker.acpi.same_group.same_holder
  simp

private theorem group_is (T0 : Type) (fi : core.ops.function.Fn T0 Std.U32 (Option Std.U32)) (f : T0)
    (g : Std.U32 → Option Std.U32) (hg : ∀ p, fi.call f p = ok (g p)) (pid : Std.U32) :
    hardware.broker.acpi.same_group.group fi pid f = ok (groupOf g pid) := by
  unfold hardware.broker.acpi.same_group.group groupOf
  rw [hg]
  cases h : g pid with
  | none => simp [core.option.Option.filter, core.option.Option.unwrap_or]
  | some x =>
    simp [core.option.Option.filter, core.option.Option.unwrap_or,
      hardware.broker.acpi.same_group.group.closure.Insts.CoreOpsFunctionFnOnceTupleSharedU32Bool.call_once]
    split_ifs <;> simp_all

/-- **Otherwise the asker holds it exactly when both are in one group.** -/
theorem same_holder_iff {T0 : Type} (fi : core.ops.function.Fn T0 Std.U32 (Option Std.U32))
    (ci : core.marker.Copy T0) (holder asker : Std.U32) (f : T0)
    (g : Std.U32 → Option Std.U32) (hg : ∀ p, fi.call f p = ok (g p)) :
    hardware.broker.acpi.same_group.same_holder fi ci holder asker f =
      ok (decide (asker ≠ 0#u32 ∧ groupOf g holder = groupOf g asker)) := by
  unfold hardware.broker.acpi.same_group.same_holder
  by_cases ha : asker = 0#u32
  · simp [ha]
  · simp [ha, group_is T0 fi f g hg]

#print axioms NonosExtraction.SameHolder.same_holder_zero
#print axioms NonosExtraction.SameHolder.same_holder_iff

end NonosExtraction.SameHolder
