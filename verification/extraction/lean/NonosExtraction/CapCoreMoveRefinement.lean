/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Move refines `Formal.Cap.Step.move`** (`move_refines`), on the extracted code
of `src/capabilities/core/relink.rs`, over a well-formed index in which every
valid handle has an index entry (`LinksCover`): when `move_cap` answers `Ok`,
the specification steps from the abstract state before to the abstract state
after, with the waiters of the emptied source woken (`cancelled`); on any
error nothing changed. The naming hypotheses are those of Copy and Mint.
-/

import NonosExtraction.CapCoreDeleteRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- Every valid handle has an index entry. -/
def LinksCover (t : Tables) : Prop := ∀ y : SlotRef, okB t y.pid y.handle = true → addrB t y = true

theorem move_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hs hd : Std.U32)
    (hslots : P.slots = 4096) (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hcls : ClassesNamed P kd t) (O : IdxOk t) (hlc : LinksCover t)
    (hsz : 2 * total t + 2 ≤ Usize.max)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val) :
    capabilities.core.relink.move_cap t clock c hs hd ⦃ r =>
      (r.1 = .Ok () → Formal.Cap.StepAs P (abs kd base t clock)
        (Formal.Cap.cancelled (abs kd base t clock) (abs kd base r.2.1 r.2.2)) (.move c.val hs.val hd.val)) ∧
      (r.1 ≠ .Ok () → r.2 = (t, clock)) ⦄ := by
  unfold capabilities.core.relink.move_cap
  simp only [handle_ok_spec, get_spec, bind_tc_ok, lift]
  split
  · rename_i hos
    split
    · rename_i hod
      split
      · simp
      · rename_i hne
        split
        · simp
        · rename_i k hk
          split
          · simp
          · rename_i hdn
            step with admits_has t c k.class
            split
            · rename_i hadm
              split
              · simp
              · rename_i hn
                obtain ⟨n, hn1⟩ : ∃ n, U64.checked_add clock 1#u64 = some n := by
                  cases e : U64.checked_add clock 1#u64 with
                  | none => rw [e] at hn; simp at hn
                  | some n => exact ⟨n, rfl⟩
                have hA := b3_post hadm
                have hokd := okB_facts hrow hod
                have hdnone : cell t ⟨c, hd⟩ = none := by
                  cases e : cell t ⟨c, hd⟩
                  · rfl
                  · rw [e] at hdn; simp at hdn
                have hsd : (⟨c, hd⟩ : SlotRef) ≠ ⟨c, hs⟩ := fun e => hne (by cases e; rfl)
                have hlook : (abs kd base t clock).lookup ⟨c.val, hs.val⟩ = some (absCap kd k) := by
                  have := lookup_abs_slot kd base t clock ⟨c, hs⟩; rw [hk] at this; exact this
                have hlands : Formal.Cap.Lands P (abs kd base t clock) ⟨c.val, hd.val⟩
                    (P.classOf (absCap kd k).obj (absCap kd k).kind) := by
                  have h4 : hd.val < P.slots := by rw [hslots]; exact hokd.2.2
                  refine ⟨maskN t c.val, maskOf_abs kd base t clock _ hA.1, hokd.2.1, h4, ?_, ?_⟩
                  · have := lookup_abs_slot kd base t clock ⟨c, hd⟩; rw [hdnone] at this; exact this
                  · show Formal.has (maskN t c.val) (P.classOf k.object.val (kd k.kind)) = true
                    rw [hcls ⟨c, hs⟩ k hk]; exact hA.2
                have hto : ∀ z, some (⟨c, hd⟩ : SlotRef) = some z →
                    addrB t z = true ∧ z ≠ ⟨c, hs⟩ ∧ ¬ DescV t z ⟨c, hs⟩ := by
                  intro z hz
                  cases hz
                  exact ⟨hlc _ hod, hsd, fun h => descV_occupied h hdnone⟩
                step with reparent_spec t ⟨c, hs⟩ (some ⟨c, hd⟩) O hto hsz
                have hrows := b5_post3
                have hoks := b5_post4
                have hcells := b5_post7
                simp only [b5_post1, if_true]
                simp only [put_spec, bind_tc_ok]
                unfold capabilities.core.relink.tick
                simp only [lift, hn1, bind_tc_ok]
                refine ⟨fun _ => ?_, fun e => absurd rfl e⟩
                have hc1 : cell tables1 ⟨c, hs⟩ ≠ none := by rw [hcells, hk]; simp
                have hcu : ∀ y, cell (putV tables1 ⟨c, hs⟩ none) y =
                    if y = ⟨c, hs⟩ then none else (cell t y).map (repoint ⟨c, hs⟩ (some ⟨c, hd⟩)) :=
                  fun y => by
                    rw [cell_putV]; by_cases hy : y = ⟨c, hs⟩ <;> simp [hy, okB_of_cell hc1, hcells]
                have hok2 : okB (putV tables1 ⟨c, hs⟩ none) c hd = true := by
                  rw [okB_putV, hoks]; exact hod
                have hcu3 : ∀ y, cell (putV (putV tables1 ⟨c, hs⟩ none) ⟨c, hd⟩ (some k)) y =
                    if y = ⟨c, hd⟩ then some k else cell (putV tables1 ⟨c, hs⟩ none) y := fun y => by
                  rw [cell_putV]; by_cases hy : y = ⟨c, hd⟩ <;> simp [hy, hok2]
                have e2 := abs_reparent_put kd base clock clock hcu (rows_trans hrows (rows_putV _ _ _))
                have e3 := abs_put kd base clock n hcu3 (rows_putV _ _ _)
                simp only [hk]
                rw [e3, e2]
                have := Formal.Cap.StepAs.move (P := P) _ c.val hs.val _ hd.val hlook hlands hacts
                unfold Formal.Cap.movePost at this
                convert this using 1
                simp only [Formal.Cap.cancelled, Formal.Cap.St.tick, Option.map_none]
                congr 1
                exact checked_add_some hn1
            · simp
    · simp
  · simp

end NonosExtraction.CapCoreView
