/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The capability core refines `Formal.Cap.Step`, on the extracted code of
`src/capabilities/core`.

`abs` reads the core tables as the state of the specification: a live table is a
process with the class mask of that table, whose table holds, at each handle, the
capability in that cell, read field by field as numbers; the clock is the
the clock of the specification. What the core does not hold (the kind of each object
as the specification names it, objects, IPC, memory and scheduling) comes from
the parameters `kd` and `base`, the same on both sides of a step. The
hypotheses only fix names: 4096 slots per table, kinds 3 and 4 as endpoint and
notification (`KindsNamed`), and the platform `classOf` agreeing with the
class each capability carries (`ClassesNamed`).

The theorems, one per call, say: when `step` answers `Ok` to a call, the
specification takes the matching step from the abstract state before to the
abstract state after; when it answers with an error, nothing changed.
-/

import NonosExtraction.CapCoreReparentRefinement
import Formal.Cap.Spec

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
open NonosExtraction.CapCoreTotal NonosExtraction.CapCoreReparent

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreRefines

attribute [local instance] Classical.propDecidable

/-- A slot reference as the slot of the specification. -/
def absSlot (s : SlotRef) : Formal.Cap.Slot := ⟨s.pid.val, s.handle.val⟩

theorem absSlot_inj {a b : SlotRef} (h : absSlot a = absSlot b) : a = b := by
  cases a; cases b
  simp only [absSlot, Formal.Cap.Slot.mk.injEq] at h
  obtain ⟨h1, h2⟩ := h
  have : _ := UScalar.eq_of_val_eq h1
  have : _ := UScalar.eq_of_val_eq h2
  simp_all

/-- A capability as the capability of the specification, `kd` naming its kind. -/
def absCap (kd : Std.U8 → Formal.Cap.Kind) (k : Cap) : Formal.Cap.Cap where
  obj := k.object.val
  kind := kd k.kind
  rights := k.rights.val
  badge := k.badge.val
  parent := k.parent.map absSlot
  born := k.born.val

/-- Table `p` class mask, 0 outside the tables. -/
def maskOf (t : Tables) (p : Nat) : Formal.Caps :=
  match t.val[p]? with
  | some T => T.mask.val
  | none => 0

theorem maskOf_of_head {a b : Tables} (h : ∀ q, headAt a q = headAt b q) (q : Nat) :
    maskOf a q = maskOf b q := by
  have := h q
  unfold headAt at this; unfold maskOf
  cases ha : a.val[q]? <;> cases hb : b.val[q]? <;> simp_all

/-- When the core admits class `cls` into table `pid`, that table class mask
    has bit `cls` in the sense of the specification. -/
theorem admits_has (t : Tables) (pid : Std.U32) (cls : Std.U8) (h : admitsB t pid cls = true) :
    Formal.has (maskOf t pid.val) cls.val = true := by
  unfold admitsB at h
  obtain ⟨T, hT, -, -, hm⟩ := @of_decide_eq_true _ (Classical.propDecidable _) h
  unfold maskOf Formal.has
  rw [hT]
  simp only
  rw [Nat.testBit, Nat.one_and_eq_mod_two, hm]; rfl

/-- `kd` and the platform `classOf` name every capability in the tables by
    the class the core stored in it. -/
def ClassesNamed (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (t : Tables) : Prop :=
  ∀ q i (k : Cap), cell t q i = some k → P.classOf k.object.val (kd k.kind) = k.class.val

/-- The core tables and clock as the state of the specification. -/
def abs (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (t : Tables) (clock : Std.U64) : Formal.Cap.St :=
  { base with
    procs := fun p => if liveAt t p = some true then
      some { mask := maskOf t p, table := fun h => (cell t p h).map (absCap kd) } else none
    clock := clock.val }

theorem get_spec (t : Tables) (s : SlotRef) :
    capabilities.core.slot.get t s = ok (if Valid t s then cell t s.pid.val s.handle.val else none) := by
  unfold capabilities.core.slot.get
  rw [live_spec, handle_ok_spec]
  simp only [bind_tc_ok]
  by_cases hv : Valid t s
  · have hlt := valid_lt t s hv
    obtain ⟨hl, h0, h4⟩ := hv
    simp only [hl, decide_true, if_true, h0, h4, and_self, lift, bind_tc_ok]
    have hp : (UScalar.cast .Usize s.pid).val < t.length := by rw [cast_u32_usize]; exact hlt
    have hh : (UScalar.cast .Usize s.handle).val < 4096 := by rw [cast_u32_usize]; exact h4
    rw [idx_eq t _ hp]; simp only [bind_tc_ok]
    rw [arr_idx_eq _ _ hh, cell_eq t _ hlt _ h4]
    simp [Valid, hl, h0, h4, cast_u32_usize]
  · unfold Valid at hv
    by_cases hl : liveAt t s.pid.val = some true
    · have : ¬ (0 < s.handle.val ∧ s.handle.val < 4096) := fun h => hv ⟨hl, h⟩
      simp [hl, this, Valid]
    · simp [hl, Valid]

theorem checked_add_some {c n : Std.U64} (h : U64.checked_add c 1#u64 = some n) : n.val = c.val + 1 := by
  have := U64.checked_add_bv_spec c 1#u64
  rw [h] at this
  simpa using this.2.1

theorem absCap_rp (kd : Std.U8 → Formal.Cap.Kind) (fr : SlotRef) (nt : Option SlotRef) (k : Cap) :
    absCap kd (rp fr nt k) = Formal.Cap.reparent (absSlot fr) (nt.map absSlot) (absCap kd k) := by
  unfold rp Formal.Cap.reparent
  by_cases h : k.parent = some fr
  · have : (absCap kd k).parent = some (absSlot fr) := by simp [absCap, h]
    rw [if_pos h, if_pos this]; rfl
  · have : ¬ (absCap kd k).parent = some (absSlot fr) := by
      intro e; apply h
      simp only [absCap] at e
      cases hk : k.parent with
      | none => rw [hk] at e; cases e
      | some y => rw [hk] at e; simp at e; rw [absSlot_inj e]
    rw [if_neg h, if_neg this]

theorem abs_lookup (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (t : Tables) (clock : Std.U64) (x : Formal.Cap.Slot) :
    (abs kd base t clock).lookup x =
      if liveAt t x.pid = some true then (cell t x.pid x.handle).map (absCap kd) else none := by
  unfold Formal.Cap.St.lookup abs
  by_cases h : liveAt t x.pid = some true <;> simp [h]

/-- **Delete refines `Formal.Cap.Step.delete`.** When `step` answers `Ok` to
    `Delete`, the specification `cap_delete` takes the abstract state before
    to the abstract state after; on an error, nothing changed. -/
theorem delete_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hd : Std.U32)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (hrun : ∃ u, base.ipc.th u = .running ∧ base.ipc.space u = c.val)
    (hstep : capabilities.core.step.step t clock c (.Delete hd) = ok (r, t', clock')) :
    (r = .Ok () → Formal.Cap.Step P (abs kd base t clock)
      (Formal.Cap.cancelled (abs kd base t clock) (abs kd base t' clock'))) ∧
    (r ≠ .Ok () → t' = t ∧ clock' = clock) := by
  unfold capabilities.core.step.step at hstep
  rw [live_spec] at hstep
  simp only [bind_tc_ok] at hstep
  by_cases hc : liveAt t c.val = some true
  · simp only [hc, decide_true, if_true] at hstep
    unfold capabilities.core.relink.delete at hstep
    rw [handle_ok_spec] at hstep
    simp only [bind_tc_ok] at hstep
    by_cases hh : 0 < hd.val ∧ hd.val < 4096
    · have hv : Valid t { pid := c, handle := hd } := ⟨hc, hh.1, hh.2⟩
      simp only [hh, decide_true, if_true, get_spec, if_pos hv, bind_tc_ok] at hstep
      simp only [and_self, decide_true, if_true] at hstep
      split at hstep
      · simp at hstep
        obtain ⟨rfl, rfl, rfl⟩ := hstep
        exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
      · rename_i k hk
        simp only [lift, bind_tc_ok] at hstep
        cases ho : U64.checked_add clock 1#u64 with
        | none =>
          simp [ho] at hstep
          obtain ⟨rfl, rfl, rfl⟩ := hstep
          exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
        | some n =>
          obtain ⟨t1, e1, l1, live1, cell1⟩ := reparent_cells t { pid := c, handle := hd } k.parent
          obtain ⟨t2, e2, l2, live2, cell2⟩ := put_cells t1 { pid := c, handle := hd } none
          simp only [ho, e1, e2, core.option.Option.is_none, bind_tc_ok] at hstep
          unfold capabilities.core.relink.tick at hstep
          simp only [lift, bind_tc_ok, ho] at hstep
          simp at hstep
          obtain ⟨rfl, rfl, rfl⟩ := hstep
          have hv1 : Valid t1 { pid := c, handle := hd } := ⟨by rw [liveAt_of_head live1]; exact hc, hh.1, hh.2⟩
          have hlook : (abs kd base t clock).lookup ⟨c.val, hd.val⟩ = some (absCap kd k) := by
            rw [abs_lookup]; simp [hc, hk]
          have hold : abs kd base t2 n =
              (((abs kd base t clock).mapCaps fun _ c' =>
                some (Formal.Cap.reparent ⟨c.val, hd.val⟩ (absCap kd k).parent c')).put
                ⟨c.val, hd.val⟩ none).tick := by
            unfold Formal.Cap.St.tick Formal.Cap.St.put Formal.Cap.St.mapCaps abs
            simp only [checked_add_some ho]
            congr 1
            funext q
            rw [liveAt_of_head live2, liveAt_of_head live1, maskOf_of_head live2, maskOf_of_head live1]
            by_cases hq : liveAt t q = some true
            · simp only [hq, if_true, Option.map]
              congr 1; congr 1; funext i
              rw [cell2, cell1]
              by_cases hqi : q = c.val ∧ i = hd.val
              · simp [hv1, hqi]
              · simp only [hv1, true_and, hqi, if_false]
                cases cell t q i <;> (simp [absCap_rp, absSlot]; try rfl)
            · simp [hq]
          have hpost : Formal.Cap.cancelled (abs kd base t clock) (abs kd base t2 n) =
              Formal.Cap.deletePost (abs kd base t clock) ⟨c.val, hd.val⟩ (absCap kd k) := by
            rw [hold]; unfold Formal.Cap.deletePost; exact Formal.Cap.cancelled_tick _ _
          refine ⟨fun _ => hpost ▸ Formal.Cap.Step.delete _ c.val hd.val _ hlook
            ⟨Formal.Cap.St.maskOf_of_lookup hlook, hrun⟩, fun e => absurd rfl e⟩
    · simp only [hh, decide_false] at hstep
      simp at hstep
      obtain ⟨rfl, rfl, rfl⟩ := hstep
      exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
  · simp only [hc, decide_false] at hstep
    simp at hstep
    obtain ⟨rfl, rfl, rfl⟩ := hstep
    exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩

/-- **Move refines `Formal.Cap.Step.move`**, on a platform with 4096 slots per
    table whose `classOf` names each capability by the class the core stored
    in it. When `step` answers `Ok`
    to `Move`, the specification `cap_move` takes the abstract state before
    to the abstract state after; on an error, nothing changed. -/
theorem move_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hs hd : Std.U32)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (hslots : P.slots = 4096) (hcls : ClassesNamed P kd t)
    (hrun : ∃ u, base.ipc.th u = .running ∧ base.ipc.space u = c.val)
    (hstep : capabilities.core.step.step t clock c (.Move hs hd) = ok (r, t', clock')) :
    (r = .Ok () → Formal.Cap.Step P (abs kd base t clock)
      (Formal.Cap.cancelled (abs kd base t clock) (abs kd base t' clock'))) ∧
    (r ≠ .Ok () → t' = t ∧ clock' = clock) := by
  unfold capabilities.core.step.step at hstep
  rw [live_spec] at hstep
  simp only [bind_tc_ok] at hstep
  by_cases hc : liveAt t c.val = some true
  · simp only [hc, decide_true, if_true] at hstep
    unfold capabilities.core.relink.move_cap at hstep
    rw [handle_ok_spec, handle_ok_spec] at hstep
    simp only [bind_tc_ok] at hstep
    by_cases hh : (0 < hs.val ∧ hs.val < 4096) ∧ (0 < hd.val ∧ hd.val < 4096) ∧ hs ≠ hd
    · obtain ⟨hhs, hhd, hne⟩ := hh
      have hvs : Valid t { pid := c, handle := hs } := ⟨hc, hhs.1, hhs.2⟩
      have hvd : Valid t { pid := c, handle := hd } := ⟨hc, hhd.1, hhd.2⟩
      simp only [hhs, hhd, hne, decide_true, if_true, if_false, get_spec, if_pos hvs, if_pos hvd,
        bind_tc_ok, and_self] at hstep
      split at hstep
      · simp at hstep
        obtain ⟨rfl, rfl, rfl⟩ := hstep
        exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
      · rename_i k hk
        by_cases hocc : (cell t c.val hd.val).isSome
        · simp only [core.option.Option.is_some, hocc, if_true] at hstep
          simp at hstep
          obtain ⟨rfl, rfl, rfl⟩ := hstep
          exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
        · have hd0 : cell t c.val hd.val = none := by simpa using hocc
          simp only [core.option.Option.is_some, hd0, Option.isSome_none] at hstep
          simp only [lift, bind_tc_ok, admits_eq] at hstep
          by_cases hadm : admitsB t c k.class = true
          swap
          · simp only [hadm, Bool.false_eq_true, if_false] at hstep
            simp at hstep
            obtain ⟨rfl, rfl, rfl⟩ := hstep
            exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
          simp only [hadm, if_true] at hstep
          cases ho : U64.checked_add clock 1#u64 with
          | none =>
            simp [ho] at hstep
            obtain ⟨rfl, rfl, rfl⟩ := hstep
            exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
          | some n =>
            obtain ⟨t1, e1, l1, live1, cell1⟩ :=
              reparent_cells t { pid := c, handle := hs } (some { pid := c, handle := hd })
            obtain ⟨t2, e2, l2, live2, cell2⟩ := put_cells t1 { pid := c, handle := hs } none
            obtain ⟨t3, e3, l3, live3, cell3⟩ := put_cells t2 { pid := c, handle := hd } (cell t c.val hs.val)
            rw [hk] at cell3
            simp only [ho, e1, e2, e3, core.option.Option.is_none, bind_tc_ok] at hstep
            unfold capabilities.core.relink.tick at hstep
            simp only [lift, bind_tc_ok, ho] at hstep
            simp at hstep
            obtain ⟨rfl, rfl, rfl⟩ := hstep
            have hv1 : Valid t1 { pid := c, handle := hs } := ⟨by rw [liveAt_of_head live1]; exact hc, hhs.1, hhs.2⟩
            have hv2 : Valid t2 { pid := c, handle := hd } :=
              ⟨by rw [liveAt_of_head live2, liveAt_of_head live1]; exact hc, hhd.1, hhd.2⟩
            have hne' : hs.val ≠ hd.val := fun e => hne (UScalar.eq_of_val_eq e)
            have hlook : (abs kd base t clock).lookup ⟨c.val, hs.val⟩ = some (absCap kd k) := by
              rw [abs_lookup]; simp [hc, hk]
            have hlands : Formal.Cap.Lands P (abs kd base t clock) ⟨c.val, hd.val⟩
                (P.classOf (absCap kd k).obj (absCap kd k).kind) := by
              refine ⟨maskOf t c.val, ?_, hhd.1, by rw [hslots]; exact hhd.2, ?_, ?_⟩
              · simp [Formal.Cap.St.maskOf, abs, hc]
              · rw [abs_lookup]; simp [hc, hd0]
              · show Formal.has (maskOf t c.val) (P.classOf k.object.val (kd k.kind)) = true
                rw [hcls _ _ k hk]; exact admits_has t c k.class hadm
            have hold : abs kd base t3 n =
                ((((abs kd base t clock).mapCaps fun _ c' =>
                  some (Formal.Cap.reparent ⟨c.val, hs.val⟩ (some ⟨c.val, hd.val⟩) c')).put
                  ⟨c.val, hs.val⟩ none).put ⟨c.val, hd.val⟩ (some (absCap kd k))).tick := by
              unfold Formal.Cap.St.tick Formal.Cap.St.put Formal.Cap.St.mapCaps abs
              simp only [checked_add_some ho]
              congr 1
              funext q
              rw [liveAt_of_head live3, liveAt_of_head live2, liveAt_of_head live1, maskOf_of_head live3,
                maskOf_of_head live2, maskOf_of_head live1]
              by_cases hq : liveAt t q = some true
              · simp only [hq, if_true, Option.map]
                congr 1; congr 1; funext i
                rw [cell3, cell2, cell1]
                by_cases hqd : q = c.val ∧ i = hd.val
                · simp [hv2, hqd]
                · by_cases hqs : q = c.val ∧ i = hs.val
                  · simp [hv1, hv2, hqs, hne', Ne.symm hne']
                  · simp only [hv1, hv2, true_and, hqd, hqs, if_false]
                    cases cell t q i <;> (simp [absCap_rp, absSlot]; try rfl)
              · simp [hq]
            have hpost : Formal.Cap.cancelled (abs kd base t clock) (abs kd base t3 n) =
                Formal.Cap.movePost (abs kd base t clock) ⟨c.val, hs.val⟩ ⟨c.val, hd.val⟩ (absCap kd k) := by
              rw [hold]; unfold Formal.Cap.movePost; exact Formal.Cap.cancelled_tick _ _
            refine ⟨fun _ => hpost ▸ Formal.Cap.Step.move _ c.val hs.val _ hd.val hlook hlands
              ⟨Formal.Cap.St.maskOf_of_lookup hlook, hrun⟩,
              fun e => absurd rfl e⟩
    · have hfail : ¬ ((0 < hs.val ∧ hs.val < 4096) ∧ (0 < hd.val ∧ hd.val < 4096)) ∨ hs = hd := by
        by_cases e : hs = hd
        · exact Or.inr e
        · exact Or.inl (fun h => hh ⟨h.1, h.2, e⟩)
      rcases hfail with hf | e
      · by_cases h1 : 0 < hs.val ∧ hs.val < 4096
        · have h2 : ¬ (0 < hd.val ∧ hd.val < 4096) := fun h2 => hf ⟨h1, h2⟩
          simp only [h1, h2, decide_true, decide_false, if_true] at hstep
          simp at hstep
          obtain ⟨rfl, rfl, rfl⟩ := hstep
          exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
        · simp only [h1, decide_false] at hstep
          simp at hstep
          obtain ⟨rfl, rfl, rfl⟩ := hstep
          exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
      · subst e
        by_cases h1 : 0 < hs.val ∧ hs.val < 4096
        · simp only [h1, decide_true, if_true] at hstep
          simp at hstep
          obtain ⟨rfl, rfl, rfl⟩ := hstep
          exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
        · simp only [h1, decide_false] at hstep
          simp at hstep
          obtain ⟨rfl, rfl, rfl⟩ := hstep
          exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
  · simp only [hc, decide_false] at hstep
    simp at hstep
    obtain ⟨rfl, rfl, rfl⟩ := hstep
    exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩


theorem within_of_and_not (r kr : Std.U16) (h : (r &&& ~~~kr).val = 0) : Formal.Within r.val kr.val := by
  unfold Formal.Within Formal.excess
  apply Nat.eq_of_testBit_eq; intro i
  have hb := congrArg (fun x => x.testBit i) h
  simp only [Nat.zero_testBit] at hb ⊢
  rw [Nat.testBit_xor, Nat.testBit_and]
  have e1 : ∀ x : Std.U16, x.val.testBit i = x.bv.getLsbD i := fun x => by
    rw [← BitVec.testBit_toNat]; rfl
  rw [e1 r, e1 kr]
  rw [e1] at hb
  simp only [UScalar.bv_and, UScalar.bv_not, BitVec.getLsbD_and, BitVec.getLsbD_not] at hb
  by_cases hi : i < 16
  · have : i < UScalarTy.U16.numBits := by simpa using hi
    simp at hb
    cases hr : r.bv.getLsbD i <;> cases hk : kr.bv.getLsbD i <;> simp_all
  · have : r.bv.getLsbD i = false := BitVec.getLsbD_of_ge _ _ (by show 16 ≤ i; omega)
    simp [this]

theorem and_not_of_within (r kr : Std.U16) (h : Formal.Within r.val kr.val) : (r &&& ~~~kr).val = 0 := by
  unfold Formal.Within Formal.excess at h
  apply Nat.eq_of_testBit_eq; intro i
  have hb := congrArg (fun x => x.testBit i) h
  simp only [Nat.zero_testBit, Nat.testBit_xor, Nat.testBit_and] at hb ⊢
  have e1 : ∀ x : Std.U16, x.val.testBit i = x.bv.getLsbD i := fun x => by
    rw [← BitVec.testBit_toNat]; rfl
  rw [e1 r, e1 kr] at hb
  rw [e1]
  simp only [UScalar.bv_and, UScalar.bv_not, BitVec.getLsbD_and, BitVec.getLsbD_not]
  cases hr : r.bv.getLsbD i <;> cases hk : kr.bv.getLsbD i <;> simp_all

theorem ne_zero_iff (x : Std.U16) : (x != 0#u16) = true ↔ x.val ≠ 0 := by
  constructor
  · intro h e; apply (show x ≠ 0#u16 by simpa using h); scalar_tac
  · intro h; simp only [bne_iff_ne, ne_eq]; intro e; apply h; rw [e]; rfl

theorem ne_zero64_iff (x : Std.U64) : (x != 0#u64) = true ↔ x.val ≠ 0 := by
  constructor
  · intro h e; apply (show x ≠ 0#u64 by simpa using h); scalar_tac
  · intro h; simp only [bne_iff_ne, ne_eq]; intro e; apply h; rw [e]; rfl

/-- `kd` names the core kind numbers as the kinds of the specification: 3 is an
    endpoint and 4 a notification, the two kinds Mint accepts. -/
def KindsNamed (kd : Std.U8 → Formal.Cap.Kind) : Prop :=
  kd capabilities.core.types.KIND_ENDPOINT = .endpoint ∧
    kd capabilities.core.types.KIND_NOTIFICATION = .notification

/-- **Copy and Mint refine `Formal.Cap.Step.copy` and `.mint`**, on a
    platform with 4096 slots per table whose `classOf` names each capability
    by the class the core stored in it, and with `kd` naming the core endpoint and notification
    kinds. When `derive` answers
    `Ok`, the matching specification step takes the abstract state before to
    the abstract state after; on an error, nothing changed. -/
theorem derive_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hs hd : Std.U32) (rights : Std.U16)
    (badge : Option Std.U64)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (hslots : P.slots = 4096) (hcls : ClassesNamed P kd t)
    (hkd : KindsNamed kd)
    (hc : liveAt t c.val = some true)
    (hrun : ∃ u, base.ipc.th u = .running ∧ base.ipc.space u = c.val)
    (hstep : capabilities.core.derive.derive t clock c hs hd rights badge = ok (r, t', clock')) :
    (r = .Ok () → Formal.Cap.Step P (abs kd base t clock) (abs kd base t' clock')) ∧
    (r ≠ .Ok () → t' = t ∧ clock' = clock) := by
  have unchanged : ∀ e, (ok (core.result.Result.Err e, t, clock) : Result _) = ok (r, t', clock') →
      (r = .Ok () → Formal.Cap.Step P (abs kd base t clock) (abs kd base t' clock')) ∧
      (r ≠ .Ok () → t' = t ∧ clock' = clock) := by
    intro e h; simp at h; obtain ⟨rfl, rfl, rfl⟩ := h
    exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
  unfold capabilities.core.derive.derive at hstep
  rw [handle_ok_spec, handle_ok_spec] at hstep
  simp only [bind_tc_ok] at hstep
  by_cases h1 : 0 < hs.val ∧ hs.val < 4096
  · simp only [h1, decide_true, if_true] at hstep
    by_cases h2 : 0 < hd.val ∧ hd.val < 4096
    · simp only [h2, decide_true, if_true] at hstep
      by_cases hne : hs = hd
      · simp only [hne, if_true] at hstep; exact unchanged _ hstep
      simp only [hne, if_false] at hstep
      have hvs : Valid t { pid := c, handle := hs } := ⟨hc, h1.1, h1.2⟩
      have hvd : Valid t { pid := c, handle := hd } := ⟨hc, h2.1, h2.2⟩
      simp only [get_spec, if_pos hvs, if_pos hvd, bind_tc_ok] at hstep
      cases hk : cell t c.val hs.val with
      | none => simp only [hk] at hstep; exact unchanged _ hstep
      | some k =>
      simp only [hk] at hstep
      simp only [and_self, decide_true, if_true] at hstep
      by_cases hocc : (cell t c.val hd.val).isSome
      · simp only [core.option.Option.is_some, hocc, if_true] at hstep; exact unchanged _ hstep
      have hd0 : cell t c.val hd.val = none := by simpa using hocc
      simp only [core.option.Option.is_some, hd0, Option.isSome_none, lift, bind_tc_ok, Bool.false_eq_true, if_false, admits_eq] at hstep
      by_cases hadm : admitsB t c k.class = true
      swap
      · simp only [hadm, Bool.false_eq_true, if_false] at hstep; exact unchanged _ hstep
      simp only [hadm, if_true] at hstep
      by_cases hr : (rights &&& ~~~k.rights) != 0#u16
      · simp only [hr, if_true] at hstep; exact unchanged _ hstep
      have hw : Formal.Within rights.val k.rights.val := by
        apply within_of_and_not
        have := (not_congr (ne_zero_iff (rights &&& ~~~k.rights))).1 (by simpa using hr)
        simpa using this
      simp only [hr, Bool.false_eq_true, if_false] at hstep
      have hne' : hs.val ≠ hd.val := fun e => hne (UScalar.eq_of_val_eq e)
      have hlook : (abs kd base t clock).lookup ⟨c.val, hs.val⟩ = some (absCap kd k) := by
        rw [abs_lookup]; simp [hc, hk]
      have hlands : Formal.Cap.Lands P (abs kd base t clock) ⟨c.val, hd.val⟩
          (P.classOf (absCap kd k).obj (absCap kd k).kind) := by
        refine ⟨maskOf t c.val, ?_, h2.1, by rw [hslots]; exact h2.2, ?_, ?_⟩
        · simp [Formal.Cap.St.maskOf, abs, hc]
        · rw [abs_lookup]; simp [hc, hd0]
        · show Formal.has (maskOf t c.val) (P.classOf k.object.val (kd k.kind)) = true
          rw [hcls _ _ k hk]; exact admits_has t c k.class hadm
      -- The post-state of a derived copy with badge `bb`.
      have post : ∀ (bb : Std.U64) (n : Std.U64), U64.checked_add clock 1#u64 = some n →
          ∀ t3, (∀ q, headAt t3 q = headAt t q) →
          (∀ q i, cell t3 q i = if Valid t { pid := c, handle := hd } ∧ q = c.val ∧ i = hd.val then
            some { k with rights := rights, badge := bb, parent := (some { pid := c, handle := hs }), born := clock }
            else cell t q i) →
          abs kd base t3 n = Formal.Cap.derivePost (abs kd base t clock) ⟨c.val, hs.val⟩
            ⟨c.val, hd.val⟩ (absCap kd k) rights.val bb.val := by
        intro bb n ho t3 live3 cell3
        unfold Formal.Cap.derivePost Formal.Cap.St.tick Formal.Cap.St.put abs
        simp only [checked_add_some ho]
        congr 1
        funext q
        rw [liveAt_of_head live3, maskOf_of_head live3]
        by_cases hq : liveAt t q = some true
        · simp only [hq, if_true, Option.map]
          congr 1; congr 1; funext i
          rw [cell3]
          by_cases hqd : q = c.val ∧ i = hd.val
          · simp [hvd, hqd, absCap, absSlot]
          · simp only [hvd, true_and, hqd, if_false]
        · simp [hq]
      cases badge with
      | none =>
        simp only at hstep
        cases ho : U64.checked_add clock 1#u64 with
        | none => simp only [ho] at hstep; exact unchanged _ hstep
        | some n =>
          obtain ⟨t3, e3, l3, live3, cell3⟩ := put_cells t { pid := c, handle := hd }
            (some { k with rights := rights, parent := (some { pid := c, handle := hs }), born := clock })
          simp only [ho, e3, bind_tc_ok] at hstep
          simp at hstep
          obtain ⟨rfl, rfl, rfl⟩ := hstep
          have hp := post k.badge n ho t3 live3 cell3
          refine ⟨fun _ => hp ▸ Formal.Cap.Step.copy _ c.val hs.val _ hd.val rights.val hlook hw hlands
            ⟨Formal.Cap.St.maskOf_of_lookup hlook, hrun⟩,
            fun e => absurd rfl e⟩
      | some b =>
        simp only at hstep
        by_cases hke : k.kind = capabilities.core.types.KIND_ENDPOINT
        · have hkk : kd k.kind = .endpoint ∨ kd k.kind = .notification := Or.inl (hke ▸ hkd.1)
          have e0 : (k.kind != capabilities.core.types.KIND_ENDPOINT) = false := by simp [hke]
          simp only [e0, Bool.false_eq_true, if_false] at hstep
          by_cases hb : k.badge != 0#u64
          · simp only [hb, if_true] at hstep; exact unchanged _ hstep
          have hb0 : k.badge.val = 0 := by
            have := (not_congr (ne_zero64_iff k.badge)).1 (by simpa using hb); simpa using this
          simp only [hb] at hstep
          cases ho : U64.checked_add clock 1#u64 with
          | none => simp only [ho] at hstep; exact unchanged _ hstep
          | some n =>
            obtain ⟨t3, e3, l3, live3, cell3⟩ := put_cells t { pid := c, handle := hd }
              (some { k with rights := rights, badge := b, parent := (some { pid := c, handle := hs }), born := clock })
            simp only [ho, e3, bind_tc_ok] at hstep
            simp at hstep
            obtain ⟨rfl, rfl, rfl⟩ := hstep
            have hp := post b n ho t3 live3 cell3
            refine ⟨fun _ => hp ▸ Formal.Cap.Step.mint _ c.val hs.val _ hd.val rights.val b.val hlook hw
              hkk hb0 hlands ⟨Formal.Cap.St.maskOf_of_lookup hlook, hrun⟩, fun e => absurd rfl e⟩
        · by_cases hkn : k.kind = capabilities.core.types.KIND_NOTIFICATION
          · have hkk : kd k.kind = .endpoint ∨ kd k.kind = .notification := Or.inr (hkn ▸ hkd.2)
            have e0 : (k.kind != capabilities.core.types.KIND_ENDPOINT) = true := by simpa using hke
            have e1 : (k.kind != capabilities.core.types.KIND_NOTIFICATION) = false := by simp [hkn]
            simp only [e0, e1, Bool.false_eq_true, if_true, if_false] at hstep
            by_cases hb : k.badge != 0#u64
            · simp only [hb, if_true] at hstep; exact unchanged _ hstep
            have hb0 : k.badge.val = 0 := by
              have := (not_congr (ne_zero64_iff k.badge)).1 (by simpa using hb); simpa using this
            simp only [hb] at hstep
            cases ho : U64.checked_add clock 1#u64 with
            | none => simp only [ho] at hstep; exact unchanged _ hstep
            | some n =>
              obtain ⟨t3, e3, l3, live3, cell3⟩ := put_cells t { pid := c, handle := hd }
                (some { k with rights := rights, badge := b, parent := (some { pid := c, handle := hs }), born := clock })
              simp only [ho, e3, bind_tc_ok] at hstep
              simp at hstep
              obtain ⟨rfl, rfl, rfl⟩ := hstep
              have hp := post b n ho t3 live3 cell3
              refine ⟨fun _ => hp ▸ Formal.Cap.Step.mint _ c.val hs.val _ hd.val rights.val b.val hlook hw
                hkk hb0 hlands ⟨Formal.Cap.St.maskOf_of_lookup hlook, hrun⟩, fun e => absurd rfl e⟩
          · have e0 : (k.kind != capabilities.core.types.KIND_ENDPOINT) = true := by simpa using hke
            have e1 : (k.kind != capabilities.core.types.KIND_NOTIFICATION) = true := by simpa using hkn
            simp only [e0, e1, if_true] at hstep; exact unchanged _ hstep
    · simp only [h2, decide_false] at hstep; exact unchanged _ hstep
  · simp only [h1, decide_false] at hstep; exact unchanged _ hstep


/-- **Copy refines `Formal.Cap.Step.copy`** through `step`. -/
theorem copy_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hs hd : Std.U32) (rights : Std.U16)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (hslots : P.slots = 4096) (hcls : ClassesNamed P kd t) (hkd : KindsNamed kd)
    (hrun : ∃ u, base.ipc.th u = .running ∧ base.ipc.space u = c.val)
    (hstep : capabilities.core.step.step t clock c (.Copy hs hd rights) = ok (r, t', clock')) :
    (r = .Ok () → Formal.Cap.Step P (abs kd base t clock) (abs kd base t' clock')) ∧
    (r ≠ .Ok () → t' = t ∧ clock' = clock) := by
  unfold capabilities.core.step.step at hstep
  rw [live_spec] at hstep
  simp only [bind_tc_ok] at hstep
  by_cases hc : liveAt t c.val = some true
  · simp only [hc, decide_true, if_true] at hstep
    exact derive_refines P kd base t clock c hs hd rights none r t' clock' hslots hcls
      hkd hc hrun hstep
  · simp only [hc, decide_false] at hstep
    simp at hstep
    obtain ⟨rfl, rfl, rfl⟩ := hstep
    exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩

/-- **Mint refines `Formal.Cap.Step.mint`** through `step`. -/
theorem mint_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hs hd : Std.U32) (rights : Std.U16)
    (badge : Std.U64)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (hslots : P.slots = 4096) (hcls : ClassesNamed P kd t)
    (hkd : KindsNamed kd)
    (hrun : ∃ u, base.ipc.th u = .running ∧ base.ipc.space u = c.val)
    (hstep : capabilities.core.step.step t clock c (.Mint hs hd rights badge) = ok (r, t', clock')) :
    (r = .Ok () → Formal.Cap.Step P (abs kd base t clock) (abs kd base t' clock')) ∧
    (r ≠ .Ok () → t' = t ∧ clock' = clock) := by
  unfold capabilities.core.step.step at hstep
  rw [live_spec] at hstep
  simp only [bind_tc_ok] at hstep
  by_cases hc : liveAt t c.val = some true
  · simp only [hc, decide_true, if_true] at hstep
    exact derive_refines P kd base t clock c hs hd rights (some badge) r t' clock' hslots hcls
      hkd hc hrun hstep
  · simp only [hc, decide_false] at hstep
    simp at hstep
    obtain ⟨rfl, rfl, rfl⟩ := hstep
    exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩

#print axioms delete_refines
#print axioms move_refines
#print axioms copy_refines
#print axioms mint_refines

end NonosExtraction.CapCoreRefines

