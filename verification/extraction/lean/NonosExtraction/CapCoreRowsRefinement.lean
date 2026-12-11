/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The core slot and index writers keep every table liveness and class mask
(`SameRows`), on the extracted code of `src/capabilities/core`: `put_link`,
`link`, `unlink` and `put`, and the walk of so revoke (`walk_rows`). So a revoke
changes the mask of no process in the specification.
-/

import NonosExtraction.CapCoreAbsRefinement
import NonosExtraction.CapCoreWalkSafeRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- Every table keeps its liveness and class mask. -/
def SameRows (t u : Tables) : Prop :=
  ∀ p : Nat, u.val[p]?.map (fun T : Table => (T.live, T.mask)) =
    t.val[p]?.map (fun T : Table => (T.live, T.mask))

theorem rows_refl (t : Tables) : SameRows t t := fun _ => rfl

theorem rows_trans {t u w : Tables} (h1 : SameRows t u) (h2 : SameRows u w) : SameRows t w :=
  fun p => (h2 p).trans (h1 p)

theorem rows_set (t : Tables) (i : Std.Usize) (T : Table) (hi : i.val < t.length)
    (hl : T.live = (t.val[i.val]).live) (hm : T.mask = (t.val[i.val]).mask) :
    SameRows t (Slice.set t i T) := by
  intro p
  by_cases hp : p = i.val
  · subst hp; simp [Slice.set_val_eq, List.getElem?_set_self hi, List.getElem?_eq_getElem hi, hl, hm]
  · simp [Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hp)]

theorem rows_setLink (t : Tables) (s : SlotRef) (l : Link) : SameRows t (setLink t s l) := by
  unfold setLink
  cases e : t.val[s.pid.val]? with
  | none => exact rows_refl t
  | some T =>
    have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
    have hT : t.val[s.pid.val] = T := (List.getElem?_eq_some_iff.mp e).2
    simp only
    split
    · exact rows_set t _ _ (by rw [cast_u32_usize]; exact hl) (by simp [hT])
        (by simp [hT])
    · exact rows_refl t

theorem rows_setSlot (t : Tables) (s : SlotRef) (v : Option Cap) : SameRows t (setSlot t s v) := by
  unfold setSlot
  cases e : t.val[s.pid.val]? with
  | none => exact rows_refl t
  | some T =>
    have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
    have hT : t.val[s.pid.val] = T := (List.getElem?_eq_some_iff.mp e).2
    exact rows_set t _ _ (by rw [cast_u32_usize]; exact hl) (by simp [hT])
      (by simp [hT])

theorem rows_unlinkV (t : Tables) (x : SlotRef) : SameRows t (unlinkV t x) := by
  unfold unlinkV
  simp only
  refine rows_trans ?_ (rows_setLink _ _ _)
  split <;> split <;> (try split) <;> (try split) <;>
    first
    | exact rows_refl t
    | exact rows_setLink _ _ _
    | exact rows_trans (rows_setLink _ _ _) (rows_setLink _ _ _)

theorem rows_linkV (t : Tables) (x : SlotRef) : SameRows t (linkV t x) := by
  unfold linkV
  split
  · exact rows_refl t
  · split
    · simp only
      refine rows_trans ?_ (rows_setLink _ _ _)
      split
      · exact rows_setLink _ _ _
      · exact rows_trans (rows_setLink _ _ _) (rows_setLink _ _ _)
    · exact rows_refl t

theorem rows_putV (t : Tables) (s : SlotRef) (v : Option Cap) : SameRows t (putV t s v) := by
  unfold putV
  split
  · simp only
    have h1 : SameRows t (if (cell t s).isSome then unlinkV t s else t) := by
      split
      · exact rows_unlinkV t s
      · exact rows_refl t
    have h2 := rows_trans h1 (rows_setSlot _ s v)
    split
    · exact rows_trans h2 (rows_linkV _ s)
    · exact h2
  · exact rows_refl t

theorem walk_loop_rows (t0 t : Tables) (a : SlotRef) (slots fuel : Std.Usize) (cur : SlotRef)
    (ok1 done1 : Bool) (h : SameRows t0 t) :
    capabilities.core.revoke.walk_loop t a slots fuel cur ok1 done1 ⦃ r => SameRows t0 r.2 ⦄ := by
  unfold capabilities.core.revoke.walk_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Tables × Std.Usize × SlotRef × Bool × Bool) =>
      st.2.1.val + (if st.2.2.2.2 then 0 else 1))
    (inv := fun (st : Tables × Std.Usize × SlotRef × Bool × Bool) => SameRows t0 st.1)
  · rintro ⟨u, f, c, o, d⟩ hu
    simp only at hu
    dsimp only
    unfold capabilities.core.revoke.walk_loop.body
    split
    · simpa using hu
    · split
      · simp_all
      · simp only [at_spec, bind_tc_ok]
        step
        split
        · simp only [slotref_eq, bind_tc_ok]
          split
          · simp_all
          · step with derived_spec
            split
            · simp only [parent_spec, bind_tc_ok]
              split
              · simp_all
              · simp only [put_spec]
                refine ⟨rows_trans hu (rows_putV _ _ _), by simp; scalar_tac⟩
            · simp_all
        · simp_all
  · exact h

/-- **Revoke walk keeps every table liveness and mask.** -/
theorem walk_rows (t : Tables) (a : SlotRef) :
    capabilities.core.revoke.walk t a ⦃ r => SameRows t r.2 ⦄ := by
  unfold capabilities.core.revoke.walk
  step with slot_count_spec
  simp only [lift, bind_tc_ok]
  step
  exact walk_loop_rows t t a _ _ a true false (rows_refl t)

theorem liveN_rows {t u : Tables} (h : SameRows t u) (p : Nat) : liveN u p = liveN t p := by
  unfold liveN; have := h p
  split
  · cases eu : u.val[p]? <;> cases et : t.val[p]? <;> simp_all
  · rfl

theorem maskN_rows {t u : Tables} (h : SameRows t u) (p : Nat) : maskN u p = maskN t p := by
  unfold maskN; have := h p
  cases eu : u.val[p]? <;> cases et : t.val[p]? <;> simp_all

end NonosExtraction.CapCoreView
