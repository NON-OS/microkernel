/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

One pass of `slot::reparent` loop keeps the index well-formed
(`idxOk_reparent_pass`), on the extracted code of `src/capabilities/core`:
re-pointing a child of `from` to `to` is emptying its slot and filling it
again (`putV_twice`), and both keep `IdxOk` when `to` is addressable and not
derived from the child, or when there is no `to` (`idxOk_put_root`).
-/

import NonosExtraction.CapCoreReparentStepRefinement
import NonosExtraction.CapCoreWalkMeasureRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem setSlot_setSlot (t : Tables) (s : SlotRef) (v v' : Option Cap) :
    setSlot (setSlot t s v) s v' = setSlot t s v' := by
  unfold setSlot
  cases e : t.val[s.pid.val]? with
  | none => simp [e]
  | some T =>
    have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
    simp only
    have e2 : (Slice.set t (UScalar.cast .Usize s.pid)
        { T with slots := T.slots.set (UScalar.cast .Usize s.handle) v }).val[s.pid.val]? =
        some { T with slots := T.slots.set (UScalar.cast .Usize s.handle) v } := by
      simp [Slice.set_val_eq, List.getElem?_set_self hl]
    rw [e2]
    have hv : (T.slots.set (UScalar.cast .Usize s.handle) v).set (UScalar.cast .Usize s.handle) v' =
        T.slots.set (UScalar.cast .Usize s.handle) v' := by
      apply Subtype.ext; simp [alloc.vec.Vec.set_val_eq]
    simp only [hv]
    apply Subtype.ext
    simp [Slice.set_val_eq]

theorem okB_setSlot (t : Tables) (s : SlotRef) (v : Option Cap) (pid h : Std.U32) :
    okB (setSlot t s v) pid h = okB t pid h := by
  unfold setSlot
  cases e : t.val[s.pid.val]? with
  | none => rfl
  | some T =>
    have hl : s.pid.val < t.val.length := (List.getElem?_eq_some_iff.mp e).1
    simp only
    unfold okB
    by_cases hq : pid.val = s.pid.val
    · rw [hq, e]; simp [Slice.set_val_eq, List.getElem?_set_self hl]
    · simp [Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hq)]

/-- Re-writing an occupied slot is emptying it and filling it again. -/
theorem putV_twice {t : Tables} {x : SlotRef} {k : Cap} (hc : cell t x ≠ none) :
    putV t x (some k) = putV (putV t x none) x (some k) := by
  have hok := okB_of_cell hc
  have hx' : cell (putV t x none) x = none := by rw [cell_putV]; simp [hok]
  have hok' : okB (putV t x none) x.pid x.handle = true := by
    rw [putV_none hc, okB_setSlot, okB_unlinkV]; exact hok
  rw [putV_new hx' hok', putV_some_occ hc, putV_none hc, setSlot_setSlot]

/-- **Filling an empty slot with a capability that has no parent keeps the
    index well-formed**: `link` leaves the index as it was. -/
theorem idxOk_put_root {t : Tables} (O : IdxOk t) {x : SlotRef} {k : Cap}
    (hx : cell t x = none) (hok : okB t x.pid x.handle = true) (hxa : addrB t x = true)
    (hk : k.parent = none) : IdxOk (putV t x (some k)) := by
  have hcell1 : ∀ y, cell (setSlot t x (some k)) y = if y = x then some k else cell t y :=
    fun y => cell_setSlot t x (some k) y hok
  have hpar1 : parentV (setSlot t x (some k)) x = none := by
    rw [parentV_eq (by rw [hcell1]; simp) (by rw [addrB_setSlot]; exact hxa)]
    unfold parV; rw [hcell1]; simpa using hk
  have hu : putV t x (some k) = setSlot t x (some k) := by
    rw [putV_new hx hok]; unfold linkV; rw [hpar1]
  have hpar : ∀ y, parV (putV t x (some k)) y = parV t y := fun y => by
    rw [hu]; unfold parV; rw [hcell1]
    split
    · rename_i e; subst e; rw [hx]; simpa using hk
    · rfl
  have hl : ∀ y, lnk (putV t x (some k)) y = lnk t y := fun y => by rw [hu, lnk_setSlot]
  refine ⟨fun q => ?_, fun y hy => ?_, fun y hy => ?_, fun y hy => ?_⟩
  · obtain ⟨L, hs, hd, hm⟩ := O.inv q
    refine ⟨L, ?_, hd, fun y => by rw [hm, hpar]⟩
    rw [hl]
    exact sibs_frame hs (fun c _ => by rw [hl]; exact ⟨rfl, rfl⟩)
  · rw [hu, addrB_setSlot]
    rw [hu, hcell1] at hy
    split at hy
    · rename_i e; rw [e]; exact hxa
    · exact O.addr y hy
  · rw [hpar] at hy; rw [hl]; exact O.free y hy
  · exact O.acyc y (descV_mono (fun a b h => by rwa [← hpar]) hy)

/-- **One pass of `reparent` keeps the index well-formed.** A child `c` of
    `from` re-pointed to `to`: either no parent, or an addressable slot that
    is not `c` and not derived from it. -/
theorem idxOk_reparent_pass {u : Tables} (O : IdxOk u) {fr c : SlotRef} {kc : Cap}
    (hpc : parV u c = some fr) (hc : cell u c = some kc) (tp : Option SlotRef)
    (hto : ∀ z, tp = some z → addrB u z = true ∧ z ≠ c ∧ ¬ DescV u z c) :
    IdxOk (putV u c (some { kc with parent := tp })) := by
  have hcn : cell u c ≠ none := by rw [hc]; simp
  have Ow := idxOk_put_none O hpc
  have hw : cell (putV u c none) c = none := by rw [cell_putV]; simp [okB_of_cell hcn]
  have hokw : okB (putV u c none) c.pid c.handle = true := by
    rw [putV_none hcn, okB_setSlot, okB_unlinkV]; exact okB_of_cell hcn
  have haw : ∀ z, addrB (putV u c none) z = addrB u z := fun z => by
    rw [putV_none hcn, addrB_setSlot, addrB_unlinkV]
  rw [putV_twice hcn]
  cases htp : tp with
  | none => exact idxOk_put_root Ow hw hokw (by rw [haw]; exact O.addr c hcn) rfl
  | some z =>
    obtain ⟨hza, hzc, hzd⟩ := hto z htp
    refine idxOk_put_fill Ow hw hokw (by rw [haw]; exact O.addr c hcn) rfl (by rw [haw]; exact hza)
      hzc (fun h => hzd (descV_mono (fun a b hab => ?_) h))
    rw [parV_putV_none hcn] at hab
    split at hab
    · cases hab
    · exact hab

end NonosExtraction.CapCoreView
