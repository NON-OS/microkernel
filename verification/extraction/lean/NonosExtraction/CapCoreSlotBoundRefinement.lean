/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The side condition of `walk_complete` and `revoke_complete`, discharged for
the shipped configuration (`slots_fit`). A table holds at most `SLOTS` =
4,096 slots (`src/capabilities/core/types.rs`, `Table::new`), and tables are
indexed by a `u32` pid, so there are at most 2^32 of them (`life::open`
grows the vector to the pid index). That is at most 2^44 slots, and twice
that plus two fits in a 64-bit `usize`, the width of every shipped target
(x86_64, aarch64, riscv64). On a 32-bit `usize` it would not, and the
theorem would then need a smaller table count.
-/

import NonosExtraction.CapCoreRevokeCompleteRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem total_le (t : Tables) (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096) :
    total t ≤ t.length * 4096 := by
  unfold total
  have : ∀ l : List Table, (∀ T ∈ l, T.slots.length ≤ 4096) →
      (l.map (fun T => T.slots.length)).sum ≤ l.length * 4096 := by
    intro l hl
    induction l with
    | nil => simp
    | cons T ts ih =>
      simp only [List.map_cons, List.sum_cons, List.length_cons]
      have h1 := hl T (List.mem_cons_self ..)
      have h2 := ih (fun T' h => hl T' (List.mem_cons_of_mem _ h))
      have h3 : (T.slots.length : Nat) = (T.slots.val.length : Nat) := rfl
      rw [Nat.succ_mul]; omega
  exact this t.val hrow

/-- **The walk fuel fits, for the shipped configuration.** -/
theorem slots_fit (t : Tables) (h64 : System.Platform.numBits = 64)
    (htab : t.length ≤ 2 ^ 32) (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096) :
    2 * total t + 2 ≤ Usize.max := by
  have h1 := total_le t hrow
  have hm : Usize.max = 2 ^ System.Platform.numBits - 1 := by
    simp [Usize.max, Usize.numBits]
  rw [hm, h64]
  have : t.length * 4096 ≤ 2 ^ 32 * 4096 := Nat.mul_le_mul_right _ htab
  omega

end NonosExtraction.CapCoreView
