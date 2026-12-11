/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

One pass of `slot::reparent` loop, on the extracted code of
`src/capabilities/core/slot.rs` (`reparent_body_eq`): when `from` list is
headed by an occupied slot `c`, the pass is `put` of `c` capability with its
parent set to `to`.
-/

import NonosExtraction.CapCoreNewStepRefinement
import NonosExtraction.CapCoreRebuildRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem length_unlinkV (t : Tables) (x : SlotRef) : (unlinkV t x).length = t.length := by
  unfold unlinkV
  simp only [length_setLink]
  split <;> split <;> (try split) <;> (try split) <;> simp [length_setLink]

/-- The slots of a row: unchanged by any index write. -/
theorem slots_setLink (t : Tables) (s : SlotRef) (l : Link) (i : Nat) :
    ((setLink t s l).val[i]?).map (·.slots) = (t.val[i]?).map (·.slots) := by
  unfold setLink
  cases e : t.val[s.pid.val]? with
  | none => rfl
  | some T =>
    simp only
    split
    · have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
      have hT : t.val[s.pid.val] = T := (List.getElem?_eq_some_iff.mp e).2
      by_cases hi : i = s.pid.val
      · subst hi; simp [Slice.set_val_eq, List.getElem?_set_self hl, e]
      · simp [Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hi)]
    · rfl

theorem slots_unlinkV (t : Tables) (x : SlotRef) (i : Nat) :
    ((unlinkV t x).val[i]?).map (·.slots) = (t.val[i]?).map (·.slots) := by
  unfold unlinkV
  simp only [slots_setLink]
  split <;> split <;> (try split) <;> (try split) <;> simp [slots_setLink]

theorem putV_some_occ {t : Tables} {x : SlotRef} {k : Cap} (hc : cell t x ≠ none) :
    putV t x (some k) = linkV (setSlot (unlinkV t x) x (some k)) x := by
  unfold putV
  rw [if_pos (okB_of_cell hc)]
  simp [Option.isSome_iff_ne_none.mpr hc]

theorem reparent_body_post (u : Tables) (fr : SlotRef) (tp : Option SlotRef) (c : SlotRef) (kc : Cap)
    (fuel : Std.Usize) (rebuilt : Bool)
    (hf : (lnk u fr).first = some c) (hc : cell u c = some kc) (hpc : kc.parent = some fr)
    (ha : addrB u c = true) (hfuel : fuel ≠ 0#usize) :
    capabilities.core.slot.reparent_loop.body fr tp u fuel rebuilt ⦃ r =>
      ∃ f1 : Std.Usize, f1.val + 1 = fuel.val ∧
        r = cont (putV u c (some { kc with parent := tp }), f1, rebuilt) ⦄ := by
  have hcn : cell u c ≠ none := by rw [hc]; simp
  have hok := okB_of_cell hcn
  unfold capabilities.core.slot.reparent_loop.body
  rw [at_spec]; simp only [bind_tc_ok, hf, hfuel, if_false]
  step as ⟨fuel1, hf1⟩
  rw [parent_of_eq, parentV_eq hcn ha]
  have hpv : parV u c = some fr := by unfold parV; rw [hc]; exact hpc
  rw [hpv]; simp only [bind_tc_ok, opt_eq, decide_true, if_true]
  rw [unlink_eq]; simp only [bind_tc_ok, lift]
  rw [putV_some_occ hcn]
  -- the row of `c` before and after the unlink
  obtain ⟨U, eU⟩ : ∃ U, u.val[c.pid.val]? = some U := by
    unfold okB at hok; cases e : u.val[c.pid.val]? with
    | none => rw [e] at hok; cases hok
    | some U => exact ⟨U, rfl⟩
  have hv : U.live = true ∧ c.handle.val ≠ 0 ∧ c.handle.val < U.slots.length := by
    simpa [okB, eU, and_assoc] using hok
  have hUc : U.slots.val[c.handle.val]'hv.2.2 = some kc := by
    rw [← hc]; simp [cell, eU, hv.1, hv.2.1, hv.2.2]
  obtain ⟨V, eV, hVs⟩ : ∃ V, (unlinkV u c).val[c.pid.val]? = some V ∧ V.slots = U.slots := by
    have := slots_unlinkV u c c.pid.val
    rw [eU] at this
    cases e : (unlinkV u c).val[c.pid.val]? with
    | none => rw [e] at this; cases this
    | some V => rw [e] at this; exact ⟨V, rfl, by simpa using this⟩
  have hVl : c.pid.val < (unlinkV u c).length := (List.getElem?_eq_some_iff.mp eV).1
  have hV : (unlinkV u c).val[c.pid.val] = V := (List.getElem?_eq_some_iff.mp eV).2
  have hw : setSlot (unlinkV u c) c (some { kc with parent := tp }) =
      Slice.set (unlinkV u c) (UScalar.cast .Usize c.pid)
        { V with slots := V.slots.set (UScalar.cast .Usize c.handle) (some { kc with parent := tp }) } := by
    simp [setSlot, eV]
  rw [hw]
  try simp only [alloc.vec.Vec.index_slice_index, alloc.vec.Vec.index_mut_slice_index]
  step*
  have ho : o1 = some k := ‹o1 = some k›
  have hk : k = kc := by
    subst t_post
    simp only [cast_u32_usize, hV, hVs] at o1_post
    rw [ho] at o1_post
    exact Option.some.inj (o1_post.trans (by simpa using hUc))
  have ht1 : t1 = V := by subst t1_post1; simp only [cast_u32_usize, hV]
  subst hk ht1 t1_post2 __post2
  rw [link_eq, bind_tc_ok, WP.spec_ok]
  have h0 : fuel.val ≠ 0 := fun h => hfuel (UScalar.eq_of_val_eq (by rw [h]; rfl))
  exact ⟨fuel1, by omega, rfl⟩

end NonosExtraction.CapCoreView
