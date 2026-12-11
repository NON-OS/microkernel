/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where a plan-partition sector lies on disk, on the extracted code of
`src/hardware/block_device/gpt/window.rs`.

The theorem: for a sector index whose disk address fits in 64 bits, `plan_at`
gives the plan partition first sector plus the index exactly when the index
is inside the partition, and nothing otherwise, so a plan read or write never
lands outside the plan partition. The sum is formed before the bound is
checked (`then_some` takes its argument eagerly), so an index whose sum would
overflow fails rather than returning none; the callers ask only for sectors 0
and 1.
-/

import NonosExtraction.ModHardwareBlockDeviceGptWindow.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_block_device_gpt_window

set_option linter.hashCommand false

namespace NonosExtraction.GptPlanAt

/-- **Inside the plan partition, or nothing.** -/
theorem plan_at_stays_inside (p : hardware.block_device.gpt.places.Places) (index : Std.U64)
    (hfit : p.plan.first.val + index.val ≤ U64.max) :
    ∃ r, hardware.block_device.gpt.window.plan_at p index = ok r ∧
      (index.val < p.plan.sectors.val → ∃ lba, r = some lba ∧ lba.val = p.plan.first.val + index.val) ∧
      (p.plan.sectors.val ≤ index.val → r = none) := by
  obtain ⟨s, hs, hsv⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := p.plan.first) (y := index)
      (by rw [UScalar.max_UScalarTy_U64_eq]; exact hfit))
  refine ⟨if index < p.plan.sectors then some s else none, ?_, ?_, ?_⟩
  · unfold hardware.block_device.gpt.window.plan_at
    simp only [hs, bind_tc_ok, core.bool.Bool.then_some]
    by_cases h : index < p.plan.sectors <;> simp [h]
  · intro h
    have : index < p.plan.sectors := (UScalar.lt_equiv _ _).2 h
    exact ⟨s, by simp [this], hsv⟩
  · intro h
    have : ¬ index < p.plan.sectors := fun e => by
      have := (UScalar.lt_equiv _ _).1 e; omega
    simp [this]

#print axioms NonosExtraction.GptPlanAt.plan_at_stays_inside

end NonosExtraction.GptPlanAt
