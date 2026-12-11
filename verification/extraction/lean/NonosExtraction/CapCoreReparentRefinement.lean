/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What the capability core `reparent` computes, on the extracted code of
`src/capabilities/core/slot.rs`.

`reparent(from, to)` walks every slot of every table and re-points each
capability whose parent is `from` at `to`. Delete uses it to hand a deleted
slot children to its own parent, and Move to follow the moved capability to
its new slot. The theorem `reparent_cells` says what it returns, cell by
cell: every capability whose parent was `from` now has parent `to`, every
other cell is unchanged, and so is each table liveness and the number of
tables. This is the per-cell form of the specification `mapCaps` with
`reparent`, which the refinement of Delete and Move rests on.
-/

import NonosExtraction.CapCoreTotalRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
open NonosExtraction.CapCoreTotal

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreReparent

attribute [local instance] Classical.propDecidable

abbrev Cap := capabilities.core.types.Cap
abbrev SlotRef := capabilities.core.types.SlotRef

/-- The capability at handle `i` of table `q`, none outside the tables. -/
def cell (t : Tables) (q i : Nat) : Option Cap :=
  match t.val[q]? with
  | some T => (T.slots.val[i]?).join
  | none => none

/-- Whether table `q` is live, none outside the tables. -/
def liveAt (t : Tables) (q : Nat) : Option Bool := (t.val[q]?).map (·.live)

/-- A capability whose parent is `fr` hangs off `to` instead. -/
noncomputable def rp (fr : SlotRef) (nt : Option SlotRef) (k : Cap) : Cap :=
  if k.parent = some fr then { k with parent := nt } else k

theorem slotref_eq_spec (a b : SlotRef) :
    capabilities.core.types.SlotRef.Insts.CoreCmpPartialEqSlotRef.eq a b = ok (decide (a = b)) := by
  unfold capabilities.core.types.SlotRef.Insts.CoreCmpPartialEqSlotRef.eq
  cases a; cases b
  split <;> simp_all

theorem opt_eq_spec (a b : Option SlotRef) :
    core.option.Option.Insts.CoreCmpPartialEqOption.eq
      capabilities.core.types.SlotRef.Insts.CoreCmpPartialEqSlotRef a b = ok (decide (a = b)) := by
  unfold core.option.Option.Insts.CoreCmpPartialEqOption.eq
  cases a <;> cases b <;> simp [slotref_eq_spec]

theorem cell_set (t : Tables) (p : Std.Usize) (hp : p.val < t.length) (h : Std.Usize)
    (hh : h.val < 4096) (v : Option Cap) (q i : Nat) :
    cell (Slice.set t p { (t.val[p.val]) with slots := (t.val[p.val]).slots.set h v }) q i =
      if q = p.val ∧ i = h.val then v else cell t q i := by
  unfold cell
  have hp' : p.val < t.val.length := hp
  by_cases hq : q = p.val
  · subst hq
    by_cases hi : i = h.val
    · subst hi; simp [Slice.set_val_eq, hp', hh]
    · simp [Slice.set_val_eq, hp', hi, Ne.symm hi]
  · simp [Slice.set_val_eq, hq, Ne.symm hq]

/-- Table `q` liveness and class mask, none outside the tables. -/
def headAt (t : Tables) (q : Nat) : Option (Bool × Std.U64) := (t.val[q]?).map (fun T => (T.live, T.mask))

theorem liveAt_of_head {a b : Tables} (h : ∀ q, headAt a q = headAt b q) (q : Nat) :
    liveAt a q = liveAt b q := by
  have := h q
  unfold headAt at this; unfold liveAt
  cases ha : a.val[q]? <;> cases hb : b.val[q]? <;> simp_all

theorem headAt_set (t : Tables) (p : Std.Usize) (hp : p.val < t.length) (x : Table)
    (hx : x.live = (t.val[p.val]).live ∧ x.mask = (t.val[p.val]).mask) (q : Nat) :
    headAt (Slice.set t p x) q = headAt t q := by
  unfold headAt
  simp only [Slice.set_val_eq]
  by_cases hq : q = p.val
  · subst hq
    simp [List.getElem?_set_self (by simpa using hp), hx, List.getElem?_eq_getElem (by simpa using hp)]
  · simp [List.getElem?_set_ne (Ne.symm hq)]

theorem cell_eq (t : Tables) (p : Nat) (hp : p < t.length) (h : Nat) (hh : h < 4096) :
    cell t p h = (t.val[p]'hp).slots.val[h]'(by simp; exact hh) := by
  unfold cell
  rw [List.getElem?_eq_getElem hp]
  simp [List.getElem?_eq_getElem (by simp; exact hh : h < (t.val[p]'hp).slots.val.length)]

/-- One pass of the inner `reparent` loop at handle `h` of table `p`
    re-points the capability there, if its parent is `fr`, and changes no
    other cell. -/
theorem reparent_inner_body_spec (fr : SlotRef) (nt : Option SlotRef) (p : Std.Usize) (t : Tables)
    (h : Std.Usize) (hp : p.val < t.length) (hh : h < capabilities.core.types.SLOTS) :
    ∃ t' h', capabilities.core.slot.reparent_loop0_loop0.body fr nt p t h = ok (cont (t', h')) ∧
      t'.length = t.length ∧ h'.val = h.val + 1 ∧ (∀ q, headAt t' q = headAt t q) ∧
      ∀ q i, cell t' q i = if q = p.val ∧ i = h.val then (cell t q i).map (rp fr nt) else cell t q i := by
  have h4 := slots_lt h hh
  obtain ⟨h1, eh1, vh1⟩ := succ_ok h (lt_max_of_lt_4096 h h4)
  have hc := cell_eq t p.val hp h.val h4
  unfold capabilities.core.slot.reparent_loop0_loop0.body
  simp only [hh, if_true, idx_eq t p hp, bind_tc_ok, arr_idx_eq _ h h4]
  split
  · rename_i heq
    refine ⟨t, h1, by rw [eh1]; rfl, rfl, vh1, fun _ => rfl, fun q i => ?_⟩
    split
    · rename_i hqi; obtain ⟨rfl, rfl⟩ := hqi; rw [hc, heq]; rfl
    · rfl
  · rename_i k heq
    rw [opt_eq_spec]; simp only [bind_tc_ok]
    split
    · rename_i hb
      have hpar : k.parent = some fr := by simpa using hb
      obtain ⟨a', ea', va'⟩ := WP.spec_imp_exists (Array.update_spec (t.val[p.val]).slots h
        (some { k with parent := nt }) (by simp; exact h4))
      refine ⟨Slice.set t p { (t.val[p.val]) with slots := a' }, h1, ?_, by simp, vh1,
        fun q => headAt_set t p hp { (t.val[p.val]) with slots := a' } ⟨rfl, rfl⟩ q, fun q i => ?_⟩
      · simp [idx_mut_eq t p hp, ea', eh1]
      · rw [va', cell_set t p hp h h4]
        split
        · rename_i hqi; obtain ⟨rfl, rfl⟩ := hqi; rw [hc, heq]; simp [rp, hpar]
        · rfl
    · rename_i hb
      have hpar : ¬ k.parent = some fr := by simpa using hb
      refine ⟨t, h1, by rw [eh1]; rfl, rfl, vh1, fun _ => rfl, fun q i => ?_⟩
      split
      · rename_i hqi; obtain ⟨rfl, rfl⟩ := hqi; rw [hc, heq]; simp [rp, hpar]
      · rfl

theorem cell_ge (t : Tables) (q i : Nat) (hi : 4096 ≤ i) : cell t q i = none := by
  unfold cell
  split
  · rename_i T _
    rw [List.getElem?_eq_none (by simp; exact hi)]; rfl
  · rfl

theorem cell_out (t : Tables) (q i : Nat) (hq : t.length ≤ q) : cell t q i = none := by
  unfold cell
  rw [List.getElem?_eq_none (by simpa using hq)]

theorem reparent_inner_spec (fr : SlotRef) (nt : Option SlotRef) (p : Std.Usize) (t : Tables)
    (hp : p.val < t.length) :
    ∃ r, capabilities.core.slot.reparent_loop0_loop0 t fr nt p 0#usize = ok r ∧
      r.length = t.length ∧ (∀ q, headAt r q = headAt t q) ∧
      ∀ q i, cell r q i = if q = p.val then (cell t q i).map (rp fr nt) else cell t q i := by
  unfold capabilities.core.slot.reparent_loop0_loop0
  have := loop_total (fun x => capabilities.core.slot.reparent_loop0_loop0.body fr nt p x.1 x.2)
    (fun x => 4096 - x.2.val)
    (fun x => x.1.length = t.length ∧ (∀ q, headAt x.1 q = headAt t q) ∧
      ∀ q i, cell x.1 q i = if q = p.val ∧ i < x.2.val then (cell t q i).map (rp fr nt) else cell t q i)
    (fun r => r.length = t.length ∧ (∀ q, headAt r q = headAt t q) ∧
      ∀ q i, cell r q i = if q = p.val then (cell t q i).map (rp fr nt) else cell t q i)
    (by
      rintro ⟨t', h⟩ ⟨hl, hlive, hcell⟩
      simp only at hl hlive hcell
      by_cases hh : h < capabilities.core.types.SLOTS
      · have h4 := slots_lt h hh
        obtain ⟨t'', h', e, hl', hv, hlive', hcell'⟩ :=
          reparent_inner_body_spec fr nt p t' h (by omega) hh
        refine Or.inl ⟨(t'', h'), e, ⟨by simp only; omega, fun q => by simp only; rw [hlive', hlive],
          fun q i => ?_⟩, by simp only; omega⟩
        simp only
        rw [hcell', hv]
        by_cases hq : q = p.val
        · by_cases hi : i = h.val
          · subst hi; rw [hcell]; simp [hq]
          · rw [hcell]; by_cases hi' : i < h.val
            · simp [hq, hi, hi', show i < h.val + 1 by omega]
            · simp [hq, hi, hi', show ¬ i < h.val + 1 by omega]
        · rw [hcell]; simp [hq]
      · have hge : 4096 ≤ h.val := by
          unfold capabilities.core.types.SLOTS at hh; simp at hh; omega
        refine Or.inr ⟨t', by unfold capabilities.core.slot.reparent_loop0_loop0.body; simp [hh],
          hl, hlive, fun q i => ?_⟩
        rw [hcell]
        by_cases hq : q = p.val
        · by_cases hi : i < h.val
          · simp [hq, hi]
          · rw [cell_ge t q i (by omega)]; simp
        · simp [hq])
    (t, 0#usize) ⟨rfl, fun _ => rfl, fun q i => by simp⟩
  simpa using this

/-- **What `reparent` computes.** It returns, with the same number of tables
    and the same liveness, every cell re-pointed by `rp fr nt`: each
    capability whose parent is `fr` now has parent `nt`, every other cell is
    as it was. -/
theorem reparent_cells (t : Tables) (fr : SlotRef) (nt : Option SlotRef) :
    ∃ r, capabilities.core.slot.reparent t fr nt = ok r ∧
      r.length = t.length ∧ (∀ q, headAt r q = headAt t q) ∧
      ∀ q i, cell r q i = (cell t q i).map (rp fr nt) := by
  unfold capabilities.core.slot.reparent capabilities.core.slot.reparent_loop0
  have := loop_total (fun x => capabilities.core.slot.reparent_loop0.body fr nt x.1 x.2)
    (fun x => t.length - x.2.val)
    (fun x => x.1.length = t.length ∧ (∀ q, headAt x.1 q = headAt t q) ∧
      ∀ q i, cell x.1 q i = if q < x.2.val then (cell t q i).map (rp fr nt) else cell t q i)
    (fun r => r.length = t.length ∧ (∀ q, headAt r q = headAt t q) ∧
      ∀ q i, cell r q i = (cell t q i).map (rp fr nt))
    (by
      rintro ⟨t', p⟩ ⟨hl, hlive, hcell⟩
      simp only at hl hlive hcell
      unfold capabilities.core.slot.reparent_loop0.body
      by_cases hp : p < Slice.len t'
      · have hp' : p.val < t'.length := by simpa using hp
        obtain ⟨r, er, hrl, hrlive, hrcell⟩ := reparent_inner_spec fr nt p t' hp'
        obtain ⟨p1, ep1, vp1⟩ := succ_ok p (lt_max_of_lt_len t' p hp')
        refine Or.inl ⟨(r, p1), by simp only [hp, if_true, er, bind_tc_ok, ep1],
          ⟨by simp only; omega, fun q => by simp only; rw [hrlive, hlive], fun q i => ?_⟩,
          by simp only; omega⟩
        simp only
        rw [hrcell, vp1]
        by_cases hq : q = p.val
        · subst hq; rw [hcell]; simp
        · rw [hcell]; by_cases hq' : q < p.val
          · simp [hq, hq', show q < p.val + 1 by omega]
          · simp [hq, hq', show ¬ q < p.val + 1 by omega]
      · have hge : t'.length ≤ p.val := by simpa using hp
        refine Or.inr ⟨t', by simp [hp], hl, hlive, fun q i => ?_⟩
        rw [hcell]
        by_cases hq : q < p.val
        · simp [hq]
        · rw [cell_out t q i (by omega)]; simp)
    (t, 0#usize) ⟨rfl, fun _ => rfl, fun q i => by simp⟩
  simpa using this

#print axioms reparent_cells

theorem live_spec (t : Tables) (pid : Std.U32) :
    capabilities.core.slot.live t pid = ok (decide (liveAt t pid.val = some true)) := by
  unfold capabilities.core.slot.live liveAt
  simp only [lift, bind_tc_ok]
  by_cases h : UScalar.cast .Usize pid < Slice.len t
  · have hl : pid.val < t.length := by
      have : (UScalar.cast .Usize pid).val < t.length := by simpa using h
      rwa [cast_u32_usize] at this
    simp only [h, if_true, idx_eq t _ (by rw [cast_u32_usize]; exact hl), cast_u32_usize]
    rw [List.getElem?_eq_getElem hl]; simp
  · have hl : t.length ≤ pid.val := by
      have : ¬ (UScalar.cast .Usize pid).val < t.length := by simpa using h
      rw [cast_u32_usize] at this; omega
    simp only [h]
    rw [List.getElem?_eq_none hl]; simp

theorem handle_ok_spec (hd : Std.U32) :
    capabilities.core.slot.handle_ok hd = ok (decide (0 < hd.val ∧ hd.val < 4096)) := by
  unfold capabilities.core.slot.handle_ok capabilities.core.types.SLOTS
  by_cases h : hd != 0#u32
  · have h0 : 0 < hd.val := by
      have : hd ≠ 0#u32 := by simpa using h
      have : hd.val ≠ 0 := fun e => this (by scalar_tac)
      omega
    simp only [h, if_true, lift, bind_tc_ok]
    have : (UScalar.cast .Usize hd < 4096#usize) = (hd.val < 4096) := by
      apply propext; constructor
      · intro x; have : (UScalar.cast .Usize hd).val < 4096 := by simpa using x
        rwa [cast_u32_usize] at this
      · intro x; have : (UScalar.cast .Usize hd).val < 4096 := by rw [cast_u32_usize]; exact x
        simpa using this
    simp [this, h0]
  · have : hd.val = 0 := by simpa using h
    simp only [h]; simp [this]

/-- A slot of a live table, at a valid handle. -/
def Valid (t : Tables) (s : SlotRef) : Prop :=
  liveAt t s.pid.val = some true ∧ 0 < s.handle.val ∧ s.handle.val < 4096

theorem valid_lt (t : Tables) (s : SlotRef) (h : Valid t s) : s.pid.val < t.length := by
  obtain ⟨hl, -⟩ := h
  unfold liveAt at hl
  by_contra hc
  rw [List.getElem?_eq_none (by simp at hc ⊢; omega)] at hl
  cases hl

/-- **What `put` computes.** It writes `v` at a valid slot and changes nothing
    else; at a slot that is not valid it changes nothing. -/
theorem put_cells (t : Tables) (s : SlotRef) (v : Option Cap) :
    ∃ r, capabilities.core.slot.put t s v = ok r ∧ r.length = t.length ∧
      (∀ q, headAt r q = headAt t q) ∧
      ∀ q i, cell r q i = if Valid t s ∧ q = s.pid.val ∧ i = s.handle.val then v else cell t q i := by
  unfold capabilities.core.slot.put
  rw [live_spec, handle_ok_spec]
  simp only [bind_tc_ok]
  by_cases hv : Valid t s
  · have hlt := valid_lt t s hv
    obtain ⟨hl, h0, h4⟩ := hv
    simp only [hl, decide_true, if_true, h0, h4, and_self, lift, bind_tc_ok]
    have hp : (UScalar.cast .Usize s.pid).val < t.length := by rw [cast_u32_usize]; exact hlt
    have hh : (UScalar.cast .Usize s.handle).val < 4096 := by rw [cast_u32_usize]; exact h4
    obtain ⟨a', ea', va'⟩ := WP.spec_imp_exists (Array.update_spec (t.val[(UScalar.cast .Usize s.pid).val]).slots
      (UScalar.cast .Usize s.handle) v (by simp only [Array.length, List.Vector.length_val]; simpa using hh))
    refine ⟨Slice.set t (UScalar.cast .Usize s.pid)
      { (t.val[(UScalar.cast .Usize s.pid).val]) with slots := a' }, ?_, by simp,
      fun q => headAt_set t _ hp { (t.val[(UScalar.cast .Usize s.pid).val]) with slots := a' } ⟨rfl, rfl⟩ q,
      fun q i => ?_⟩
    · have ea2 := ea'; simp only [cast_u32_usize] at ea2
      simp [idx_mut_eq t _ hp, ea2]
    · rw [va', cell_set t _ hp _ hh, cast_u32_usize, cast_u32_usize]
      simp [hl, h0, h4, Valid]
  · refine ⟨t, ?_, rfl, fun _ => rfl, fun q i => by simp [hv]⟩
    unfold Valid at hv
    by_cases hl : liveAt t s.pid.val = some true
    · have : ¬ (0 < s.handle.val ∧ s.handle.val < 4096) := fun h => hv ⟨hl, h⟩
      simp [hl, this]
    · simp [hl]

#print axioms put_cells

end NonosExtraction.CapCoreReparent
