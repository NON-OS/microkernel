/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The writers of the core keep the tables' shape (`SameShape`): as many tables, each
with as many slots, on the extracted code of `src/capabilities/core`. So the
number of slots (`total_shape`) and the bound carry of every row from one step to
the next.
-/

import NonosExtraction.CapCorePutRefinement
import NonosExtraction.CapCoreCountRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- As many tables, each with as many slots. -/
def SameShape (t u : Tables) : Prop :=
  u.length = t.length ∧ ∀ i : Nat, (u.val[i]?).map (fun T : Table => T.slots.length) =
    (t.val[i]?).map (fun T : Table => T.slots.length)

theorem shape_refl (t : Tables) : SameShape t t := ⟨rfl, fun _ => rfl⟩

theorem shape_trans {t u w : Tables} (h1 : SameShape t u) (h2 : SameShape u w) : SameShape t w :=
  ⟨h2.1.trans h1.1, fun i => (h2.2 i).trans (h1.2 i)⟩

theorem shape_set (t : Tables) (i : Std.Usize) (T : Table) (hi : i.val < t.length)
    (hs : T.slots.length = (t.val[i.val]).slots.length) : SameShape t (Slice.set t i T) := by
  refine ⟨by simp, fun p => ?_⟩
  by_cases hp : p = i.val
  · subst hp; simp [Slice.set_val_eq, List.getElem?_set_self hi, List.getElem?_eq_getElem hi, hs]
  · simp [Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hp)]

theorem shape_setLink (t : Tables) (s : SlotRef) (l : Link) : SameShape t (setLink t s l) := by
  unfold setLink
  cases e : t.val[s.pid.val]? with
  | none => exact shape_refl t
  | some T =>
    have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
    have hT : t.val[s.pid.val] = T := (List.getElem?_eq_some_iff.mp e).2
    simp only
    split
    · exact shape_set t _ _ (by rw [cast_u32_usize]; exact hl) (by simp [hT])
    · exact shape_refl t

theorem shape_setSlot (t : Tables) (s : SlotRef) (v : Option Cap) : SameShape t (setSlot t s v) := by
  unfold setSlot
  cases e : t.val[s.pid.val]? with
  | none => exact shape_refl t
  | some T =>
    have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
    have hT : t.val[s.pid.val] = T := (List.getElem?_eq_some_iff.mp e).2
    exact shape_set t _ _ (by rw [cast_u32_usize]; exact hl) (by simp [hT, alloc.vec.Vec.set_val_eq])

theorem shape_unlinkV (t : Tables) (x : SlotRef) : SameShape t (unlinkV t x) := by
  unfold unlinkV
  simp only
  refine shape_trans ?_ (shape_setLink _ _ _)
  split <;> split <;> (try split) <;> (try split) <;>
    first
    | exact shape_refl t
    | exact shape_setLink _ _ _
    | exact shape_trans (shape_setLink _ _ _) (shape_setLink _ _ _)

theorem shape_linkV (t : Tables) (x : SlotRef) : SameShape t (linkV t x) := by
  unfold linkV
  split
  · exact shape_refl t
  · split
    · simp only
      refine shape_trans ?_ (shape_setLink _ _ _)
      split
      · exact shape_setLink _ _ _
      · exact shape_trans (shape_setLink _ _ _) (shape_setLink _ _ _)
    · exact shape_refl t

theorem shape_putV (t : Tables) (s : SlotRef) (v : Option Cap) : SameShape t (putV t s v) := by
  unfold putV
  split
  · simp only
    have h1 : SameShape t (if (cell t s).isSome then unlinkV t s else t) := by
      split
      · exact shape_unlinkV t s
      · exact shape_refl t
    have h2 := shape_trans h1 (shape_setSlot _ s v)
    split
    · exact shape_trans h2 (shape_linkV _ s)
    · exact h2
  · exact shape_refl t

theorem total_shape {t u : Tables} (h : SameShape t u) : total u = total t := by
  unfold total
  have : u.val.map (fun T : Table => T.slots.length) = t.val.map (fun T : Table => T.slots.length) := by
    apply List.ext_getElem?
    intro i
    simpa [List.getElem?_map] using h.2 i
  rw [this]

theorem rows_bound_shape {t u : Tables} (h : SameShape t u) (hb : ∀ T ∈ t.val, T.slots.length ≤ 4096) :
    ∀ T ∈ u.val, T.slots.length ≤ 4096 := by
  intro T hT
  obtain ⟨i, hi, rfl⟩ := List.getElem_of_mem hT
  have := h.2 i
  rw [List.getElem?_eq_getElem hi] at this
  cases e : t.val[i]? with
  | none => rw [e] at this; cases this
  | some T' =>
    rw [e] at this
    simp only [Option.map_some, Option.some.injEq] at this
    rw [this]; exact hb T' (List.mem_of_getElem? e)

/-- Every capability held was made from one held before, with the same
    object, kind and class. -/
def CellsFrom (t u : Tables) : Prop :=
  ∀ (y : SlotRef) (k : Cap), cell u y = some k → ∃ (y' : SlotRef) (k' : Cap), cell t y' = some k' ∧
    k.object = k'.object ∧ k.kind = k'.kind ∧ k.class = k'.class

theorem cellsFrom_refl (t : Tables) : CellsFrom t t :=
  fun y k h => ⟨y, k, h, rfl, rfl, rfl⟩

theorem cellsFrom_trans {t u w : Tables} (h1 : CellsFrom t u) (h2 : CellsFrom u w) :
    CellsFrom t w := by
  intro y k h
  obtain ⟨y1, k1, h1', e1, e2, e3⟩ := h2 y k h
  obtain ⟨y2, k2, h2', f1, f2, f3⟩ := h1 y1 k1 h1'
  exact ⟨y2, k2, h2', e1.trans f1, e2.trans f2, e3.trans f3⟩

theorem cellsFrom_putV (t : Tables) (x : SlotRef) (v : Option Cap)
    (hv : ∀ k, v = some k → ∃ (y' : SlotRef) (k' : Cap), cell t y' = some k' ∧
      k.object = k'.object ∧ k.kind = k'.kind ∧ k.class = k'.class) :
    CellsFrom t (putV t x v) := by
  intro y k h
  rw [cell_putV] at h
  split at h
  · exact hv k h
  · exact ⟨y, k, h, rfl, rfl, rfl⟩

theorem cellsFrom_sub {t u : Tables} (hc : ∀ y k, cell u y = some k → cell t y = some k) :
    CellsFrom t u := fun y k h => ⟨y, k, hc y k h, rfl, rfl, rfl⟩

theorem cellsFrom_putV' {t u : Tables} (hu : CellsFrom t u) (x : SlotRef) (v : Option Cap)
    (hv : ∀ k, v = some k → ∃ (y' : SlotRef) (k' : Cap), cell t y' = some k' ∧
      k.object = k'.object ∧ k.kind = k'.kind ∧ k.class = k'.class) :
    CellsFrom t (putV u x v) := by
  intro y k h
  rw [cell_putV] at h
  split at h
  · exact hv k h
  · exact hu y k h

end NonosExtraction.CapCoreView
