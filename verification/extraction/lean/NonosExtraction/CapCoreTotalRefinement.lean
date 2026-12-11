/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The capability core `step` is total, on the extracted code of
`src/capabilities/core`.

`step` is the one entry point of the capability core: Copy, Mint, Move,
Delete and Revoke over the table of every process. The theorem `core_total` says
that for every table slice, clock, caller and call, `step` returns: it never
indexes out of bounds, never overflows, and every loop it runs stops. Its
result also keeps the number of tables. The loops stop because each one walks
a bounded index (a process number below the slice length, a handle below
`SLOTS`) or, for the descendant walk in Revoke, spends a fuel that falls by
one on every step.
-/

import NonosExtraction.ModCapabilitiesCoreStep.Funs

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreTotal

abbrev Table := capabilities.core.types.Table
abbrev Tables := Slice Table

/-- A loop whose body, from every state that holds an invariant, either steps
    to a state that holds it with a smaller measure, or stops with a result
    that holds a postcondition, returns such a result. -/
theorem loop_total {α β : Type} (body : α → Result (ControlFlow α β))
    (μ : α → Nat) (I : α → Prop) (Q : β → Prop)
    (h : ∀ x, I x → (∃ y, body x = ok (cont y) ∧ I y ∧ μ y < μ x) ∨
      (∃ r, body x = ok (done r) ∧ Q r)) :
    ∀ x, I x → ∃ r, loop body x = ok r ∧ Q r := by
  intro x
  induction hm : μ x using Nat.strong_induction_on generalizing x with
  | _ n ih =>
    intro hx
    rcases h x hx with ⟨y, hy, hIy, hμ⟩ | ⟨r, hr, hq⟩
    · obtain ⟨r, hr, hq⟩ := ih (μ y) (hm ▸ hμ) y rfl hIy
      refine ⟨r, ?_, hq⟩
      rw [loop]; simp only [hy]; exact hr
    · refine ⟨r, ?_, hq⟩
      rw [loop]; simp only [hr]

theorem cast_u32_usize (x : Std.U32) : (UScalar.cast .Usize x).val = x.val :=
  UScalar.cast_val_mod_pow_greater_numBits_eq _ _ (by
    simp only [UScalarTy.numBits]; cases System.Platform.numBits_eq <;> simp [*])

theorem live_ok (t : Tables) (pid : Std.U32) :
    ∃ b, capabilities.core.slot.live t pid = ok b ∧ (b = true → pid.val < t.length) := by
  unfold capabilities.core.slot.live
  simp only [lift, bind_tc_ok]
  by_cases h : UScalar.cast .Usize pid < Slice.len t
  · have hl : (UScalar.cast .Usize pid).val < t.length := by simpa using h
    rw [cast_u32_usize] at hl
    simp only [h, if_true]
    have := Slice.index_usize_spec t (UScalar.cast .Usize pid) (by rw [cast_u32_usize]; exact hl)
    obtain ⟨x, hx, -⟩ := WP.spec_imp_exists this
    exact ⟨x.live, by simp [hx], fun _ => hl⟩
  · simp [h]

theorem handle_ok_ok (hd : Std.U32) :
    ∃ b, capabilities.core.slot.handle_ok hd = ok b ∧ (b = true → hd.val < 4096) := by
  unfold capabilities.core.slot.handle_ok capabilities.core.types.SLOTS
  by_cases h : hd != 0#u32
  · simp only [h, if_true, lift, bind_tc_ok]
    refine ⟨_, rfl, fun hb => ?_⟩
    have : (UScalar.cast .Usize hd).val < 4096 := by simpa using hb
    rwa [cast_u32_usize] at this
  · simp only [h]; exact ⟨false, rfl, by simp⟩

theorem table_slots_len (x : Table) : x.slots.length = 4096 := by
  simp

theorem get_ok (t : Tables) (s : capabilities.core.types.SlotRef) :
    ∃ o, capabilities.core.slot.get t s = ok o := by
  unfold capabilities.core.slot.get
  obtain ⟨b, hb, hbv⟩ := live_ok t s.pid
  rw [hb]; simp only [bind_tc_ok]
  cases b
  · simp
  · obtain ⟨c, hc, hcv⟩ := handle_ok_ok s.handle
    rw [hc]; simp only [bind_tc_ok]
    cases c
    · simp
    · simp only [if_true, lift, bind_tc_ok]
      obtain ⟨x, hx, -⟩ := WP.spec_imp_exists (Slice.index_usize_spec t (UScalar.cast .Usize s.pid)
        (by rw [cast_u32_usize]; exact hbv rfl))
      rw [hx]; simp only [bind_tc_ok]
      obtain ⟨y, hy, -⟩ := WP.spec_imp_exists (Array.index_usize_spec x.slots (UScalar.cast .Usize s.handle)
        (by rw [cast_u32_usize, table_slots_len]; exact hcv rfl))
      exact ⟨y, hy⟩

theorem put_ok (t : Tables) (s : capabilities.core.types.SlotRef) (v : Option capabilities.core.types.Cap) :
    ∃ t', capabilities.core.slot.put t s v = ok t' ∧ t'.length = t.length := by
  unfold capabilities.core.slot.put
  obtain ⟨b, hb, hbv⟩ := live_ok t s.pid
  rw [hb]; simp only [bind_tc_ok]
  cases b
  · simp
  · obtain ⟨c, hc, hcv⟩ := handle_ok_ok s.handle
    rw [hc]; simp only [bind_tc_ok]
    cases c
    · simp
    · simp only [if_true, lift, bind_tc_ok]
      obtain ⟨⟨x, back⟩, hx, hxv, hback⟩ := WP.spec_imp_exists (Slice.index_mut_usize_spec t (UScalar.cast .Usize s.pid)
        (by rw [cast_u32_usize]; exact hbv rfl))
      rw [hx]; simp only [bind_tc_ok]
      obtain ⟨y, hy, -⟩ := WP.spec_imp_exists (Array.update_spec x.slots (UScalar.cast .Usize s.handle) v
        (by rw [cast_u32_usize, table_slots_len]; exact hcv rfl))
      show ∃ t', (x.slots.update (UScalar.cast .Usize s.handle) v >>= fun a =>
        ok (back { live := x.live, mask := x.mask, slots := a })) = ok t' ∧ _
      rw [hy]; simp only [bind_tc_ok]
      refine ⟨_, rfl, ?_⟩
      subst hback; simp


theorem idx_eq (t : Tables) (p : Std.Usize) (hp : p.val < t.length) :
    Slice.index_usize t p = ok (t.val[p.val]) := by
  obtain ⟨x, hx, hv⟩ := WP.spec_imp_exists (Slice.index_usize_spec t p hp)
  rw [hx, hv]

/-- Whether table `pid` is live and its mask has bit `cls`. -/
noncomputable def admitsB (t : Tables) (pid : Std.U32) (cls : Std.U8) : Bool :=
  @decide (∃ T, t.val[pid.val]? = some T ∧ T.live = true ∧ cls.val < 64 ∧
    (T.mask.val >>> cls.val) % 2 = 1) (Classical.propDecidable _)

theorem admits_eq (t : Tables) (pid : Std.U32) (cls : Std.U8) :
    capabilities.core.slot.admits t pid cls = ok (admitsB t pid cls) := by
  unfold capabilities.core.slot.admits capabilities.core.slot.live admitsB
  simp only [lift, bind_tc_ok]
  by_cases h : UScalar.cast .Usize pid < Slice.len t
  · have hl : pid.val < t.length := by
      have : (UScalar.cast .Usize pid).val < t.length := by simpa using h
      rwa [cast_u32_usize] at this
    have hp : (UScalar.cast .Usize pid).val < t.length := by rw [cast_u32_usize]; exact hl
    have hT : t.val[pid.val]? = some (t.val[pid.val]'hl) := List.getElem?_eq_getElem hl
    simp only [h, if_true, idx_eq t _ hp, bind_tc_ok]
    have e : (t.val[(UScalar.cast .Usize pid).val]'hp) = t.val[pid.val]'hl := by
      simp only [cast_u32_usize]
    rw [e]
    by_cases hlive : (t.val[pid.val]'hl).live = true
    · simp only [hlive, if_true]
      by_cases hc : cls < 64#u8
      · have hc' : cls.val < 64 := by simpa using hc
        simp only [hc, if_true]
        obtain ⟨z, ez, vz, -⟩ := WP.spec_imp_exists (U64.ShiftRight_spec (t.val[pid.val]'hl).mask cls hc')
        rw [ez]; simp only [bind_tc_ok]
        congr 1
        have hz : (z &&& 1#u64 = 1#u64) ↔ (z.val % 2 = 1) := by
          constructor
          · intro h; have := congrArg UScalar.val h; simp [Nat.and_one_is_mod] at this; exact this
          · intro h; apply UScalar.eq_of_val_eq; simp [Nat.and_one_is_mod, h]
        simp only [decide_eq_decide]
        rw [hz, vz]
        constructor
        · intro hm; exact ⟨_, hT, hlive, hc', hm⟩
        · rintro ⟨T, hT', -, -, hm⟩; rw [hT] at hT'; cases hT'; exact hm
      · have hc' : ¬ cls.val < 64 := by simpa using hc
        simp only [hc, if_false]
        congr 1; symm; rw [decide_eq_false_iff_not]; rintro ⟨T, -, -, h3, -⟩; exact hc' h3
    · simp only [hlive, Bool.false_eq_true, if_false]
      congr 1; symm; rw [decide_eq_false_iff_not]
      rintro ⟨T, hT', h2, -⟩; rw [hT] at hT'; cases hT'; exact hlive h2
  · have hl : t.length ≤ pid.val := by
      have : ¬ (UScalar.cast .Usize pid).val < t.length := by simpa using h
      rw [cast_u32_usize] at this; omega
    simp only [h, if_false, bind_tc_ok, Bool.false_eq_true]
    congr 1; symm; rw [decide_eq_false_iff_not]
    rintro ⟨T, hT', -⟩; rw [List.getElem?_eq_none hl] at hT'; cases hT'

theorem idx_mut_eq (t : Tables) (p : Std.Usize) (hp : p.val < t.length) :
    Slice.index_mut_usize t p = ok (t.val[p.val], Slice.set t p) := by
  unfold Slice.index_mut_usize; rw [idx_eq t p hp]; rfl

theorem arr_idx_eq (a : Std.Array (Option capabilities.core.types.Cap) 4096#usize) (h : Std.Usize)
    (hh : h.val < 4096) : Array.index_usize a h = ok (a.val[h.val]'(by simp; exact hh)) := by
  obtain ⟨x, hx, hv⟩ := WP.spec_imp_exists (Array.index_usize_spec a h (by simp; exact hh))
  rw [hx, hv]

theorem arr_update_ok (a : Std.Array (Option capabilities.core.types.Cap) 4096#usize) (h : Std.Usize)
    (v : Option capabilities.core.types.Cap) (hh : h.val < 4096) :
    ∃ a', Array.update a h v = ok a' := by
  obtain ⟨x, hx, -⟩ := WP.spec_imp_exists (Array.update_spec a h v (by simp; exact hh))
  exact ⟨x, hx⟩

theorem succ_ok (h : Std.Usize) (hh : h.val < Usize.max) :
    ∃ h1 : Std.Usize, h + 1#usize = ok h1 ∧ h1.val = h.val + 1 := by
  obtain ⟨x, hx, hv⟩ := WP.spec_imp_exists (Usize.add_spec (x := h) (y := 1#usize) (by
    simp; omega))
  exact ⟨x, hx, by simpa using hv⟩

theorem slotref_eq_ok (a b : capabilities.core.types.SlotRef) :
    ∃ r, capabilities.core.types.SlotRef.Insts.CoreCmpPartialEqSlotRef.eq a b = ok r := by
  unfold capabilities.core.types.SlotRef.Insts.CoreCmpPartialEqSlotRef.eq
  split <;> exact ⟨_, rfl⟩

theorem opt_eq_ok (a b : Option capabilities.core.types.SlotRef) :
    ∃ r, core.option.Option.Insts.CoreCmpPartialEqOption.eq
      capabilities.core.types.SlotRef.Insts.CoreCmpPartialEqSlotRef a b = ok r := by
  unfold core.option.Option.Insts.CoreCmpPartialEqOption.eq
  cases a <;> cases b <;> simp only []
  all_goals first | exact ⟨_, rfl⟩ | exact slotref_eq_ok _ _

theorem lt_max_of_lt_4096 (h : Std.Usize) (hh : h.val < 4096) : h.val < Usize.max := by
  scalar_tac

theorem lt_max_of_lt_len (t : Tables) (p : Std.Usize) (hp : p.val < t.length) : p.val < Usize.max := by
  have : t.length ≤ Usize.max := by scalar_tac
  omega

theorem slots_lt (h : Std.Usize) (hh : h < capabilities.core.types.SLOTS) : h.val < 4096 := by
  unfold capabilities.core.types.SLOTS at hh; simpa using hh

/-- One pass of the inner `reparent` loop either moves to the next handle,
    keeping the number of tables, or stops. -/
theorem reparent_inner_body (from1 : capabilities.core.types.SlotRef)
    (to1 : Option capabilities.core.types.SlotRef) (p : Std.Usize) (t : Tables) (h : Std.Usize)
    (hp : p.val < t.length) :
    (∃ t' h', capabilities.core.slot.reparent_loop0_loop0.body from1 to1 p t h = ok (cont (t', h')) ∧
      t'.length = t.length ∧ h'.val = h.val + 1 ∧ h.val < 4096) ∨
    capabilities.core.slot.reparent_loop0_loop0.body from1 to1 p t h = ok (done t) := by
  unfold capabilities.core.slot.reparent_loop0_loop0.body
  by_cases hh : h < capabilities.core.types.SLOTS
  · left
    have h4 := slots_lt h hh
    obtain ⟨h1, eh1, vh1⟩ := succ_ok h (lt_max_of_lt_4096 h h4)
    simp only [hh, if_true, idx_eq t p hp, bind_tc_ok, arr_idx_eq _ h h4]
    split
    · exact ⟨t, h1, by rw [eh1]; rfl, rfl, vh1, h4⟩
    · rename_i k _
      obtain ⟨b, eb⟩ := opt_eq_ok k.parent (some from1)
      rw [eb]; simp only [bind_tc_ok]
      split
      · obtain ⟨a', ea'⟩ := arr_update_ok (t.val[p.val]).slots h (some { k with parent := to1 }) h4
        refine ⟨Slice.set t p { (t.val[p.val]) with slots := a' }, h1, ?_, by simp, vh1, h4⟩
        simp [idx_mut_eq t p hp, ea', eh1]
      · exact ⟨t, h1, by rw [eh1]; rfl, rfl, vh1, h4⟩
  · right; simp [hh]

theorem reparent_inner_total (from1 : capabilities.core.types.SlotRef)
    (to1 : Option capabilities.core.types.SlotRef) (p : Std.Usize) (t : Tables) (h : Std.Usize)
    (hp : p.val < t.length) :
    ∃ r, capabilities.core.slot.reparent_loop0_loop0 t from1 to1 p h = ok r ∧ r.length = t.length := by
  unfold capabilities.core.slot.reparent_loop0_loop0
  have := loop_total (fun x => capabilities.core.slot.reparent_loop0_loop0.body from1 to1 p x.1 x.2)
    (fun x => 4096 - x.2.val) (fun x => x.1.length = t.length) (fun r => r.length = t.length)
    (by
      rintro ⟨t', h'⟩ ht'
      rcases reparent_inner_body from1 to1 p t' h' (by simp only at ht'; omega) with
        ⟨t'', h'', e, hl, hv, h4⟩ | e
      · exact Or.inl ⟨(t'', h''), e, by simp only at ht' ⊢; omega, by simp only; omega⟩
      · exact Or.inr ⟨t', e, ht'⟩)
    (t, h) rfl
  simpa using this

theorem reparent_outer_body (from1 : capabilities.core.types.SlotRef)
    (to1 : Option capabilities.core.types.SlotRef) (t : Tables) (p : Std.Usize) :
    (∃ t' p', capabilities.core.slot.reparent_loop0.body from1 to1 t p = ok (cont (t', p')) ∧
      t'.length = t.length ∧ p'.val = p.val + 1 ∧ p.val < t.length) ∨
    capabilities.core.slot.reparent_loop0.body from1 to1 t p = ok (done t) := by
  unfold capabilities.core.slot.reparent_loop0.body
  by_cases hp : p < Slice.len t
  · left
    have hp' : p.val < t.length := by simpa using hp
    obtain ⟨r, er, hr⟩ := reparent_inner_total from1 to1 p t 0#usize hp'
    obtain ⟨p1, ep1, vp1⟩ := succ_ok p (lt_max_of_lt_len t p hp')
    simp only [hp, if_true, er, bind_tc_ok, ep1]
    exact ⟨r, p1, rfl, hr, vp1, hp'⟩
  · right; simp [hp]

theorem reparent_total (t : Tables) (from1 : capabilities.core.types.SlotRef)
    (to1 : Option capabilities.core.types.SlotRef) :
    ∃ r, capabilities.core.slot.reparent t from1 to1 = ok r ∧ r.length = t.length := by
  unfold capabilities.core.slot.reparent capabilities.core.slot.reparent_loop0
  have := loop_total (fun x => capabilities.core.slot.reparent_loop0.body from1 to1 x.1 x.2)
    (fun x => t.length - x.2.val) (fun x => x.1.length = t.length) (fun r => r.length = t.length)
    (by
      rintro ⟨t', p'⟩ ht'
      rcases reparent_outer_body from1 to1 t' p' with ⟨t'', p'', e, hl, hv, hlt⟩ | e
      · exact Or.inl ⟨(t'', p''), e, by simp only at ht' ⊢; omega, by simp only at ht' ⊢; omega⟩
      · exact Or.inr ⟨t', e, ht'⟩)
    (t, 0#usize) rfl
  simpa using this

theorem pred_ok (l : Std.U64) (hl : l > 0#u64) :
    ∃ l1 : Std.U64, l - 1#u64 = ok l1 ∧ l1.val + 1 = l.val := by
  have : 0 < l.val := by simpa using hl
  obtain ⟨x, hx, hv⟩ := WP.spec_imp_exists (U64.sub_spec (x := l) (y := 1#u64) (by simp; omega))
  exact ⟨x, hx, by simp at hv; omega⟩

theorem is_desc_body (t : Tables) (a at1 : capabilities.core.types.SlotRef) (left : Std.U64) :
    (∃ at2 l1, capabilities.core.revoke.is_desc_loop.body t a at1 left = ok (cont (at2, l1)) ∧
      l1.val < left.val) ∨
    (∃ b, capabilities.core.revoke.is_desc_loop.body t a at1 left = ok (done b)) := by
  unfold capabilities.core.revoke.is_desc_loop.body
  by_cases hl : left > 0#u64
  · obtain ⟨o, eo⟩ := get_ok t at1
    simp only [hl, if_true, eo, bind_tc_ok]
    split
    · exact Or.inr ⟨_, rfl⟩
    · split
      · exact Or.inr ⟨_, rfl⟩
      · rename_i y _
        obtain ⟨b, eb⟩ := slotref_eq_ok y a
        simp only [eb, bind_tc_ok]
        split
        · exact Or.inr ⟨_, rfl⟩
        · obtain ⟨l1, el1, vl1⟩ := pred_ok left hl
          simp only [el1, bind_tc_ok]
          exact Or.inl ⟨_, _, rfl, by omega⟩
  · simp only [hl]; exact Or.inr ⟨_, rfl⟩

theorem is_desc_total (t : Tables) (fuel : Std.U64) (x a : capabilities.core.types.SlotRef) :
    ∃ b, capabilities.core.revoke.is_desc t fuel x a = ok b := by
  unfold capabilities.core.revoke.is_desc capabilities.core.revoke.is_desc_loop
  obtain ⟨b, e, -⟩ := loop_total (fun y => capabilities.core.revoke.is_desc_loop.body t a y.1 y.2)
    (fun y => y.2.val) (fun _ => True) (fun _ => True)
    (by
      rintro ⟨at1, left⟩ -
      rcases is_desc_body t a at1 left with ⟨at2, l1, e, hl⟩ | ⟨b, e⟩
      · exact Or.inl ⟨(at2, l1), e, trivial, hl⟩
      · exact Or.inr ⟨b, e, trivial⟩)
    (x, fuel) trivial
  exact ⟨b, e⟩

theorem revoke0_inner_body (clock : Std.U64) (caller slot : Std.U32) (p : Std.Usize) (t : Tables)
    (h : Std.Usize) :
    (∃ t' h', capabilities.core.revoke.revoke_loop0_loop0.body clock caller slot p t h = ok (cont (t', h')) ∧
      t'.length = t.length ∧ h'.val = h.val + 1 ∧ h.val < 4096) ∨
    capabilities.core.revoke.revoke_loop0_loop0.body clock caller slot p t h = ok (done t) := by
  unfold capabilities.core.revoke.revoke_loop0_loop0.body
  by_cases hh : h < capabilities.core.types.SLOTS
  · left
    have h4 := slots_lt h hh
    obtain ⟨h1, eh1, vh1⟩ := succ_ok h (lt_max_of_lt_4096 h h4)
    let s : capabilities.core.types.SlotRef := { pid := UScalar.cast .U32 p, handle := UScalar.cast .U32 h }
    obtain ⟨b, eb⟩ := is_desc_total t clock s { pid := caller, handle := slot }
    simp only [hh, if_true, lift, bind_tc_ok]
    rw [eb]; simp only [bind_tc_ok]
    split
    · obtain ⟨o, eo⟩ := get_ok t s
      rw [eo]; simp only [bind_tc_ok]
      split
      · simp only [bind_tc_ok, eh1]; exact ⟨t, h1, rfl, rfl, vh1, h4⟩
      · rename_i _ k
        obtain ⟨t', et', ht'⟩ := put_ok t s (some { k with parent := some { pid := caller, handle := slot } })
        rw [et']; simp only [bind_tc_ok, eh1]; exact ⟨t', h1, rfl, ht', vh1, h4⟩
    · simp only [bind_tc_ok, eh1]; exact ⟨t, h1, rfl, rfl, vh1, h4⟩
  · right; simp [hh]

theorem revoke1_inner_body (caller slot : Std.U32) (p : Std.Usize) (t : Tables) (h : Std.Usize) :
    (∃ t' h', capabilities.core.revoke.revoke_loop1_loop0.body caller slot p t h = ok (cont (t', h')) ∧
      t'.length = t.length ∧ h'.val = h.val + 1 ∧ h.val < 4096) ∨
    capabilities.core.revoke.revoke_loop1_loop0.body caller slot p t h = ok (done t) := by
  unfold capabilities.core.revoke.revoke_loop1_loop0.body
  by_cases hh : h < capabilities.core.types.SLOTS
  · left
    have h4 := slots_lt h hh
    obtain ⟨h1, eh1, vh1⟩ := succ_ok h (lt_max_of_lt_4096 h h4)
    let s : capabilities.core.types.SlotRef := { pid := UScalar.cast .U32 p, handle := UScalar.cast .U32 h }
    obtain ⟨o, eo⟩ := get_ok t s
    simp only [hh, if_true, lift, bind_tc_ok]
    rw [eo]; simp only [bind_tc_ok]
    split
    · simp only [bind_tc_ok, eh1]; exact ⟨t, h1, rfl, rfl, vh1, h4⟩
    · rename_i _ k
      obtain ⟨b, eb⟩ := opt_eq_ok k.parent (some { pid := caller, handle := slot })
      rw [eb]; simp only [bind_tc_ok]
      split
      · obtain ⟨t', et', ht'⟩ := put_ok t s none
        rw [et']; simp only [bind_tc_ok, eh1]; exact ⟨t', h1, rfl, ht', vh1, h4⟩
      · simp only [bind_tc_ok, eh1]; exact ⟨t, h1, rfl, rfl, vh1, h4⟩
  · right; simp [hh]

theorem revoke0_inner_total (clock : Std.U64) (caller slot : Std.U32) (p : Std.Usize) (t : Tables)
    (h : Std.Usize) :
    ∃ r, capabilities.core.revoke.revoke_loop0_loop0 t clock caller slot p h = ok r ∧
      r.length = t.length := by
  unfold capabilities.core.revoke.revoke_loop0_loop0
  have := loop_total (fun x => capabilities.core.revoke.revoke_loop0_loop0.body clock caller slot p x.1 x.2)
    (fun x => 4096 - x.2.val) (fun x => x.1.length = t.length) (fun r => r.length = t.length)
    (by
      rintro ⟨t', h'⟩ ht'
      rcases revoke0_inner_body clock caller slot p t' h' with ⟨t'', h'', e, hl, hv, h4⟩ | e
      · exact Or.inl ⟨(t'', h''), e, by simp only at ht' ⊢; omega, by simp only; omega⟩
      · exact Or.inr ⟨t', e, ht'⟩)
    (t, h) rfl
  simpa using this

theorem revoke1_inner_total (caller slot : Std.U32) (p : Std.Usize) (t : Tables) (h : Std.Usize) :
    ∃ r, capabilities.core.revoke.revoke_loop1_loop0 t caller slot p h = ok r ∧
      r.length = t.length := by
  unfold capabilities.core.revoke.revoke_loop1_loop0
  have := loop_total (fun x => capabilities.core.revoke.revoke_loop1_loop0.body caller slot p x.1 x.2)
    (fun x => 4096 - x.2.val) (fun x => x.1.length = t.length) (fun r => r.length = t.length)
    (by
      rintro ⟨t', h'⟩ ht'
      rcases revoke1_inner_body caller slot p t' h' with ⟨t'', h'', e, hl, hv, h4⟩ | e
      · exact Or.inl ⟨(t'', h''), e, by simp only at ht' ⊢; omega, by simp only; omega⟩
      · exact Or.inr ⟨t', e, ht'⟩)
    (t, h) rfl
  simpa using this

theorem revoke0_total (clock : Std.U64) (caller slot : Std.U32) (t : Tables) :
    ∃ r, capabilities.core.revoke.revoke_loop0 t clock caller slot 0#usize = ok r ∧
      r.length = t.length := by
  unfold capabilities.core.revoke.revoke_loop0
  have := loop_total (fun x => capabilities.core.revoke.revoke_loop0.body clock caller slot x.1 x.2)
    (fun x => t.length - x.2.val) (fun x => x.1.length = t.length) (fun r => r.length = t.length)
    (by
      rintro ⟨t', p'⟩ ht'
      simp only at ht'
      unfold capabilities.core.revoke.revoke_loop0.body
      by_cases hp : p' < Slice.len t'
      · have hp' : p'.val < t'.length := by simpa using hp
        obtain ⟨r, er, hr⟩ := revoke0_inner_total clock caller slot p' t' 1#usize
        obtain ⟨p1, ep1, vp1⟩ := succ_ok p' (lt_max_of_lt_len t' p' hp')
        refine Or.inl ⟨(r, p1), ?_, by simp only; omega, by simp only; omega⟩
        simp only [hp, if_true, er, bind_tc_ok, ep1]
      · exact Or.inr ⟨t', by simp [hp], ht'⟩)
    (t, 0#usize) rfl
  simpa using this

theorem revoke1_total (caller slot : Std.U32) (t : Tables) :
    ∃ r, capabilities.core.revoke.revoke_loop1 t caller slot 0#usize = ok r ∧
      r.length = t.length := by
  unfold capabilities.core.revoke.revoke_loop1
  have := loop_total (fun x => capabilities.core.revoke.revoke_loop1.body caller slot x.1 x.2)
    (fun x => t.length - x.2.val) (fun x => x.1.length = t.length) (fun r => r.length = t.length)
    (by
      rintro ⟨t', p'⟩ ht'
      simp only at ht'
      unfold capabilities.core.revoke.revoke_loop1.body
      by_cases hp : p' < Slice.len t'
      · have hp' : p'.val < t'.length := by simpa using hp
        obtain ⟨r, er, hr⟩ := revoke1_inner_total caller slot p' t' 1#usize
        obtain ⟨p1, ep1, vp1⟩ := succ_ok p' (lt_max_of_lt_len t' p' hp')
        refine Or.inl ⟨(r, p1), ?_, by simp only; omega, by simp only; omega⟩
        simp only [hp, if_true, er, bind_tc_ok, ep1]
      · exact Or.inr ⟨t', by simp [hp], ht'⟩)
    (t, 0#usize) rfl
  simpa using this

/-- What a call returns: an answer, the tables, the clock, with as many tables
    as it was given. -/
def Returns (t : Tables) (x : Result ((core.result.Result Unit capabilities.core.types.CapError) ×
    Tables × Std.U64)) : Prop :=
  ∃ r t' c', x = ok (r, t', c') ∧ t'.length = t.length

theorem returns_ok {t : Tables} {r c} : Returns t (ok (r, t, c)) := ⟨r, t, c, rfl, rfl⟩

theorem derive_total (t : Tables) (clock : Std.U64) (caller src dst : Std.U32) (rights : Std.U16)
    (badge : Option Std.U64) :
    Returns t (capabilities.core.derive.derive t clock caller src dst rights badge) := by
  unfold capabilities.core.derive.derive
  obtain ⟨b1, e1, -⟩ := handle_ok_ok src
  obtain ⟨b2, e2, -⟩ := handle_ok_ok dst
  obtain ⟨o1, eo1⟩ := get_ok t { pid := caller, handle := src }
  obtain ⟨o2, eo2⟩ := get_ok t { pid := caller, handle := dst }
  simp only [e1, e2, eo1, eo2, bind_tc_ok, lift, admits_eq]
  repeat' split
  all_goals first
    | exact returns_ok
    | (obtain ⟨t', et', ht'⟩ := put_ok t { pid := caller, handle := dst } _
       rw [et']; exact ⟨_, t', _, rfl, ht'⟩)

theorem tick_ok (clock : Std.U64) : ∃ r c, capabilities.core.relink.tick clock = ok (r, c) := by
  unfold capabilities.core.relink.tick
  simp only [lift, bind_tc_ok]
  split <;> exact ⟨_, _, rfl⟩

theorem move_total (t : Tables) (clock : Std.U64) (caller src dst : Std.U32) :
    Returns t (capabilities.core.relink.move_cap t clock caller src dst) := by
  unfold capabilities.core.relink.move_cap
  obtain ⟨b1, e1, -⟩ := handle_ok_ok src
  obtain ⟨b2, e2, -⟩ := handle_ok_ok dst
  obtain ⟨o1, eo1⟩ := get_ok t { pid := caller, handle := src }
  obtain ⟨o2, eo2⟩ := get_ok t { pid := caller, handle := dst }
  obtain ⟨t1, et1, ht1⟩ := reparent_total t { pid := caller, handle := src } (some { pid := caller, handle := dst })
  obtain ⟨t2, et2, ht2⟩ := put_ok t1 { pid := caller, handle := src } none
  obtain ⟨t3, et3, ht3⟩ := put_ok t2 { pid := caller, handle := dst } o1
  obtain ⟨r, c, er⟩ := tick_ok clock
  simp only [e1, e2, eo1, eo2, bind_tc_ok, lift, et1, et2, et3, er, admits_eq]
  repeat' split
  all_goals first
    | exact returns_ok
    | exact ⟨r, t3, c, rfl, by omega⟩

theorem delete_total (t : Tables) (clock : Std.U64) (caller slot : Std.U32) :
    Returns t (capabilities.core.relink.delete t clock caller slot) := by
  unfold capabilities.core.relink.delete
  obtain ⟨b1, e1, -⟩ := handle_ok_ok slot
  obtain ⟨o1, eo1⟩ := get_ok t { pid := caller, handle := slot }
  obtain ⟨r, c, er⟩ := tick_ok clock
  simp only [e1, eo1, bind_tc_ok, lift]
  repeat' split
  all_goals first
    | exact returns_ok
    | (rename_i k _
       obtain ⟨t1, et1, ht1⟩ := reparent_total t { pid := caller, handle := slot } k.parent
       obtain ⟨t2, et2, ht2⟩ := put_ok t1 { pid := caller, handle := slot } none
       simp only [et1, et2, er, bind_tc_ok]
       exact ⟨r, t2, c, rfl, by omega⟩)

theorem revoke_total (t : Tables) (clock : Std.U64) (caller slot : Std.U32) :
    Returns t (capabilities.core.revoke.revoke t clock caller slot) := by
  unfold capabilities.core.revoke.revoke
  obtain ⟨b1, e1, -⟩ := handle_ok_ok slot
  obtain ⟨o1, eo1⟩ := get_ok t { pid := caller, handle := slot }
  obtain ⟨t1, et1, ht1⟩ := revoke0_total clock caller slot t
  obtain ⟨t2, et2, ht2⟩ := revoke1_total caller slot t1
  simp only [e1, eo1, bind_tc_ok, lift, et1, et2]
  repeat' split
  all_goals first
    | exact returns_ok
    | exact ⟨_, t2, _, rfl, by omega⟩

/-- **The capability core `step` is total.** For every slice of process
    tables, every clock, every caller and every call, `step` returns, with as
    many tables as it was given: no index out of bounds, no overflow, and
    every loop stops. -/
theorem core_total (t : Tables) (clock : Std.U64) (caller : Std.U32)
    (call : capabilities.core.types.Call) :
    ∃ r t' c', capabilities.core.step.step t clock caller call = ok (r, t', c') ∧
      t'.length = t.length := by
  unfold capabilities.core.step.step
  obtain ⟨b, eb, -⟩ := live_ok t caller
  rw [eb]; simp only [bind_tc_ok]
  split
  · cases call with
    | Copy src dst rights => exact derive_total t clock caller src dst rights none
    | Mint src dst rights badge => exact derive_total t clock caller src dst rights (some badge)
    | Move src dst => exact move_total t clock caller src dst
    | Delete slot => exact delete_total t clock caller slot
    | Revoke slot => exact revoke_total t clock caller slot
  · exact returns_ok

#print axioms core_total

end NonosExtraction.CapCoreTotal
