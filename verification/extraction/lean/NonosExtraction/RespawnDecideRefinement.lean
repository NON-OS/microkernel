/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A capsule is respawned only under its restart limit and past its
debounce**, on the extracted `should_respawn` of
`src/services/lifecycle/state/respawn.rs`. `should_respawn_spec`:
`should_respawn` never panics, and it answers yes exactly when the
restart count is below the limit and either the capsule has never
exited or at least the debounce time has passed since its last exit.
The atomics are read as the values they hold; nothing here speaks of
ordering or of two processors racing.
-/

import ServicesLifecycleStateRespawn.Funs

open Aeneas Aeneas.Std Result
open nonos_x_services_lifecycle_state_respawn

set_option linter.hashCommand false

namespace NonosExtraction.RespawnDecide

theorem sat_sub_val (x y : Std.U64) : (core.num.U64.saturating_sub x y).val = x.val - y.val := by
  simp only [core.num.U64.saturating_sub, UScalar.saturating_sub]
  have hx : x.val < 2 ^ 64 := by scalar_tac
  simp only [UScalar.val, BitVec.toNat_ofNat, UScalarTy.numBits, Nat.zero_max]
  exact Nat.mod_eq_of_lt (by simp only [UScalar.val] at hx; omega)

theorem should_respawn_spec (st : services.lifecycle.state.types.CapsuleState) (now : Std.U64) :
    services.lifecycle.state.respawn.CapsuleState.should_respawn st now ⦃ b =>
      b = true ↔ (st.restart_count.val < st.max_restarts.val ∧
        (st.last_exit_ms.val = 0 ∨ st.debounce_ms.val ≤ now.val - st.last_exit_ms.val)) ⦄ := by
  unfold services.lifecycle.state.respawn.CapsuleState.should_respawn
    services.lifecycle.state.respawn.CapsuleState.restart_count
    services.lifecycle.state.respawn.CapsuleState.last_exit_ms
  simp only [core.sync.atomic.AtomicU32Align4U32.load, core.sync.atomic.AtomicU64Align8U64.load, Std.aLoad,
    Std.loadOk, if_true, bind_tc_ok, lift]
  split
  · rename_i h
    simp only [WP.spec_ok, Bool.false_eq_true, false_iff, not_and]
    intro hlt; scalar_tac
  · rename_i h
    split
    · rename_i h0
      simp only [WP.spec_ok, true_iff]
      exact ⟨by scalar_tac, Or.inl (by rw [h0]; rfl)⟩
    · rename_i h0
      simp only [WP.spec_ok, decide_eq_true_eq, ge_iff_le]
      have h0' : st.last_exit_ms.val ≠ 0 := fun e => h0 (UScalar.eq_of_val_eq (by simpa using e))
      have hle : st.debounce_ms ≤ core.num.U64.saturating_sub now st.last_exit_ms ↔
          st.debounce_ms.val ≤ now.val - st.last_exit_ms.val := by
        rw [← sat_sub_val]; exact Iff.rfl
      rw [hle]
      constructor
      · intro hd; exact ⟨by scalar_tac, Or.inr hd⟩
      · rintro ⟨_, hz | hd⟩
        · exact absurd hz h0'
        · exact hd

#print axioms should_respawn_spec

end NonosExtraction.RespawnDecide
