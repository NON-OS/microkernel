/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The capability core tables as two plain views, on the extracted code of
`src/capabilities/core`: `cell` reads the capability a slot holds, `lnk` the
derivation-index entry beside it. Each table is as long as its process asked
for, so a slot is readable when its table is live, its handle is not 0 and it
is before the end of the table (`Valid`). The readers of the extracted code,
`handle_ok`, `get`, `addressable` and `at`, never fail and return exactly
these views.
-/

import NonosExtraction.ModCapabilitiesCoreStep.Funs

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

abbrev Table := capabilities.core.types.Table
abbrev Tables := Slice Table
abbrev Cap := capabilities.core.types.Cap
abbrev SlotRef := capabilities.core.types.SlotRef
abbrev Link := capabilities.core.links.Link

/-- The capability at `s`: none outside a live table, at handle 0, or past
    the end of the table. -/
def cell (t : Tables) (s : SlotRef) : Option Cap :=
  match t.val[s.pid.val]? with
  | some T => if T.live = true ∧ s.handle.val ≠ 0 then (T.slots.val[s.handle.val]?).join else none
  | none => none

/-- The index entry at `s`: empty outside a live table or past its end. -/
def lnk (t : Tables) (s : SlotRef) : Link :=
  match t.val[s.pid.val]? with
  | some T => if T.live = true then
      (T.links.val[s.handle.val]?).getD capabilities.core.links.Link.NONE
    else capabilities.core.links.Link.NONE
  | none => capabilities.core.links.Link.NONE

theorem cast_u32_usize (x : Std.U32) : (UScalar.cast .Usize x).val = x.val :=
  UScalar.cast_val_mod_pow_greater_numBits_eq _ _ (by
    simp only [UScalarTy.numBits]; cases System.Platform.numBits_eq <;> simp [*])

theorem idx_eq (t : Tables) (p : Std.Usize) (hp : p.val < t.length) :
    Slice.index_usize t p = ok (t.val[p.val]) := by
  obtain ⟨x, hx, hv⟩ := WP.spec_imp_exists (Slice.index_usize_spec t p hp)
  rw [hx, hv]

/-- Whether table `pid` is live. -/
def liveB (t : Tables) (pid : Std.U32) : Bool :=
  match t.val[pid.val]? with | some T => T.live | none => false

theorem live_spec (t : Tables) (pid : Std.U32) :
    capabilities.core.slot.live t pid = ok (liveB t pid) := by
  unfold capabilities.core.slot.live liveB
  simp only [lift, bind_tc_ok]
  by_cases h : UScalar.cast .Usize pid < Slice.len t
  · have hl : pid.val < t.length := by
      have : (UScalar.cast .Usize pid).val < t.length := by simpa using h
      rwa [cast_u32_usize] at this
    simp only [h, if_true]
    rw [idx_eq t _ (by rw [cast_u32_usize]; exact hl)]
    simp only [bind_tc_ok, cast_u32_usize]
    rw [List.getElem?_eq_getElem hl]
  · have hl : ¬ pid.val < t.length := by
      intro hl; apply h
      have : (UScalar.cast .Usize pid).val < t.length := by rw [cast_u32_usize]; exact hl
      simpa using this
    simp only [h, if_false]
    rw [List.getElem?_eq_none (by simpa using hl)]

/-- Slot `h` of table `pid` exists: a live table, handle not 0, before the
    the end of the table. -/
def okB (t : Tables) (pid h : Std.U32) : Bool :=
  match t.val[pid.val]? with
  | some T => T.live && h.val != 0 && decide (h.val < T.slots.length)
  | none => false

theorem handle_ok_spec (t : Tables) (pid h : Std.U32) :
    capabilities.core.slot.handle_ok t pid h = ok (okB t pid h) := by
  unfold capabilities.core.slot.handle_ok okB
  rw [live_spec]; simp only [bind_tc_ok, liveB]
  cases e : t.val[pid.val]? with
  | none => simp
  | some T =>
    have hl : pid.val < t.length := by
      have := List.getElem?_eq_some_iff.mp e; exact this.1
    have hT : t.val[pid.val] = T := by
      have := List.getElem?_eq_some_iff.mp e; exact this.2
    simp only
    by_cases hlv : T.live = true
    · simp only [hlv, if_true, Bool.true_and]
      by_cases h0 : h != 0#u32
      · simp only [h0, if_true, lift, bind_tc_ok]
        rw [idx_eq t _ (by rw [cast_u32_usize]; exact hl)]
        simp only [bind_tc_ok, cast_u32_usize, hT]
        have : (h.val != 0) = true := by
          simp only [bne_iff_ne, ne_eq] at h0 ⊢
          intro e0; apply h0; exact UScalar.eq_of_val_eq (by simpa using e0)
        rw [this, Bool.true_and]
        congr 1
        simp [UScalar.lt_equiv]
      · have hz : h.val = 0 := by simpa using h0
        simp [h0, hz]
    · simp [hlv]

theorem get_spec (t : Tables) (s : SlotRef) :
    capabilities.core.slot.get t s = ok (cell t s) := by
  unfold capabilities.core.slot.get cell
  rw [handle_ok_spec]; simp only [bind_tc_ok, okB]
  cases e : t.val[s.pid.val]? with
  | none => simp
  | some T =>
    have hl : s.pid.val < t.length := (List.getElem?_eq_some_iff.mp e).1
    have hT : t.val[s.pid.val] = T := (List.getElem?_eq_some_iff.mp e).2
    simp only
    by_cases hlv : T.live = true
    · by_cases h0 : s.handle.val = 0
      · simp [hlv, h0]
      · by_cases hh : s.handle.val < T.slots.length
        · simp only [hlv, h0, hh, ne_eq, not_false_eq_true, decide_true,
            if_true, lift, bind_tc_ok, and_self]
          rw [idx_eq t _ (by rw [cast_u32_usize]; exact hl)]
          simp only [bind_tc_ok, cast_u32_usize, hT, alloc.vec.Vec.index_slice_index]
          obtain ⟨x, hx, hv⟩ := WP.spec_imp_exists
            (alloc.vec.Vec.index_usize_spec T.slots (UScalar.cast .Usize s.handle)
              (by rw [cast_u32_usize]; exact hh))
          rw [hx]
          have h0' : (s.handle.val != 0) = true := by simpa using h0
          simp only [hv, h0', Bool.and_true, if_true, cast_u32_usize,
            List.getElem?_eq_getElem hh, Option.join]
          cases T.slots.val[s.handle.val] <;> rfl
        · simp [hlv, h0, hh]
    · simp [hlv]

/-- Slot `s` has an index entry: a live table, before the end of the index. -/
def addrB (t : Tables) (s : SlotRef) : Bool :=
  match t.val[s.pid.val]? with
  | some T => T.live && decide (s.handle.val < T.links.length)
  | none => false

theorem addressable_spec (t : Tables) (s : SlotRef) :
    capabilities.core.links.addressable t s = ok (addrB t s) := by
  unfold capabilities.core.links.addressable addrB
  simp only [lift, bind_tc_ok]
  cases e : t.val[s.pid.val]? with
  | none =>
    have : ¬ s.pid.val < t.length := fun h => by
      rw [List.getElem?_eq_getElem h] at e; cases e
    have : ¬ UScalar.cast .Usize s.pid < Slice.len t := by
      intro h; apply this
      have : (UScalar.cast .Usize s.pid).val < t.length := by simpa using h
      rwa [cast_u32_usize] at this
    simp [this]
  | some T =>
    have hl : s.pid.val < t.length := (List.getElem?_eq_some_iff.mp e).1
    have hT : t.val[s.pid.val] = T := (List.getElem?_eq_some_iff.mp e).2
    have hc : UScalar.cast .Usize s.pid < Slice.len t := by
      have : (UScalar.cast .Usize s.pid).val < t.length := by rw [cast_u32_usize]; exact hl
      simpa using this
    simp only [hc, if_true]
    rw [idx_eq t _ (by rw [cast_u32_usize]; exact hl)]
    simp only [bind_tc_ok, cast_u32_usize, hT]
    cases T.live <;> simp [UScalar.lt_equiv]

theorem at_spec (t : Tables) (s : SlotRef) :
    capabilities.core.links.at t s = ok (lnk t s) := by
  unfold capabilities.core.links.at lnk
  rw [addressable_spec]; simp only [bind_tc_ok, addrB]
  cases e : t.val[s.pid.val]? with
  | none => simp
  | some T =>
    have hl : s.pid.val < t.length := (List.getElem?_eq_some_iff.mp e).1
    have hT : t.val[s.pid.val] = T := (List.getElem?_eq_some_iff.mp e).2
    simp only
    by_cases hlv : T.live = true
    · by_cases hh : s.handle.val < T.links.length
      · simp only [hlv, hh, decide_true, Bool.and_self, if_true, lift, bind_tc_ok]
        rw [idx_eq t _ (by rw [cast_u32_usize]; exact hl)]
        simp only [bind_tc_ok, cast_u32_usize, hT, alloc.vec.Vec.index_slice_index]
        obtain ⟨x, hx, hv⟩ := WP.spec_imp_exists
          (alloc.vec.Vec.index_usize_spec T.links (UScalar.cast .Usize s.handle)
            (by rw [cast_u32_usize]; exact hh))
        rw [hx]
        simp only [hv, cast_u32_usize, List.getElem?_eq_getElem hh, Option.getD_some]
      · simp [hlv, hh]
    · simp [hlv]

end NonosExtraction.CapCoreView
