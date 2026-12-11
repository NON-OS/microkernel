/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Delete refines `Formal.Cap.Step.delete`** (`delete_refines`), on the
extracted code of `src/capabilities/core/relink.rs`, over a well-formed index
whose parent fields name addressable slots (`ParAddr`): when `delete` answers
`Ok`, the specification steps from the abstract state before to the abstract
state after, with the waiters of the emptied slot woken (`cancelled`); on any
error nothing changed.
-/

import NonosExtraction.CapCoreAbsReparentRefinement
import NonosExtraction.CapCoreDeriveRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- Every parent a capability names is an addressable slot. -/
def ParAddr (t : Tables) : Prop := ∀ y z, parV t y = some z → addrB t z = true

theorem delete_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c h : Std.U32)
    (O : IdxOk t) (hpa : ParAddr t) (hsz : 2 * total t + 2 ≤ Usize.max)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val) :
    capabilities.core.relink.delete t clock c h ⦃ r =>
      (r.1 = .Ok () → Formal.Cap.StepAs P (abs kd base t clock)
        (Formal.Cap.cancelled (abs kd base t clock) (abs kd base r.2.1 r.2.2)) (.delete c.val h.val)) ∧
      (r.1 ≠ .Ok () → r.2 = (t, clock)) ⦄ := by
  unfold capabilities.core.relink.delete
  simp only [handle_ok_spec, get_spec, bind_tc_ok, lift]
  split
  · split
    · simp
    · rename_i k hk
      split
      · simp
      · rename_i hn
        obtain ⟨n, hn1⟩ : ∃ n, U64.checked_add clock 1#u64 = some n := by
          cases e : U64.checked_add clock 1#u64 with
          | none => rw [e] at hn; simp at hn
          | some n => exact ⟨n, rfl⟩
        have hnv := checked_add_some hn1
        have hcn : cell t ⟨c, h⟩ ≠ none := by rw [hk]; simp
        have hto : ∀ z, k.parent = some z →
            addrB t z = true ∧ z ≠ ⟨c, h⟩ ∧ ¬ DescV t z ⟨c, h⟩ := by
          intro z hz
          have hpz : parV t ⟨c, h⟩ = some z := by unfold parV; rw [hk]; exact hz
          exact ⟨hpa _ _ hpz, fun e => O.acyc _ (e ▸ DescV.child hpz),
            fun hd => O.acyc _ (descV_trans hd (DescV.child hpz))⟩
        step with reparent_spec t ⟨c, h⟩ k.parent O hto hsz
        have hrows := b2_post3
        have hcells := b2_post7
        simp only [b2_post1, if_true]
        simp only [put_spec, bind_tc_ok]
        unfold capabilities.core.relink.tick
        simp only [lift, hn1, bind_tc_ok]
        refine ⟨fun _ => ?_, fun e => absurd rfl e⟩
        have hc1 : cell tables1 ⟨c, h⟩ ≠ none := by rw [hcells, hk]; simp
        have hcu : ∀ y, cell (putV tables1 ⟨c, h⟩ none) y =
            if y = ⟨c, h⟩ then none else (cell t y).map (repoint ⟨c, h⟩ k.parent) := fun y => by
          rw [cell_putV]; by_cases hy : y = ⟨c, h⟩ <;> simp [hy, okB_of_cell hc1, hcells]
        have hl : (abs kd base t clock).lookup ⟨c.val, h.val⟩ = some (absCap kd k) := by
          have := lookup_abs_slot kd base t clock ⟨c, h⟩; rw [hk] at this; exact this
        have e := abs_reparent_put kd base clock n hcu (rows_trans hrows (rows_putV _ _ _))
        rw [e]
        have := Formal.Cap.StepAs.delete (P := P) _ c.val h.val _ hl hacts
        unfold Formal.Cap.deletePost at this
        convert this using 1
        simp only [Formal.Cap.cancelled, Formal.Cap.St.tick, Option.map_none]
        congr 1
  · simp

end NonosExtraction.CapCoreView
