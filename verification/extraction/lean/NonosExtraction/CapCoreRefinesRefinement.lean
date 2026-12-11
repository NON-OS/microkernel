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
process whose table holds, at each handle, the capability in that cell, read
field by field as numbers; the clock is the clock of the specification. What the
core does not hold (class masks, the kind of each object as the specification
names it, objects, IPC, memory and scheduling) comes from the parameters `M`,
`kd` and `base`, the same on both sides of a step.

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

/-- The core tables and clock as the state of the specification. -/
def abs (M : Nat → Formal.Caps) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (t : Tables) (clock : Std.U64) : Formal.Cap.St :=
  { base with
    procs := fun p => if liveAt t p = some true then
      some { mask := M p, table := fun h => (cell t p h).map (absCap kd) } else none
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

theorem abs_lookup (M : Nat → Formal.Caps) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (t : Tables) (clock : Std.U64) (x : Formal.Cap.Slot) :
    (abs M kd base t clock).lookup x =
      if liveAt t x.pid = some true then (cell t x.pid x.handle).map (absCap kd) else none := by
  unfold Formal.Cap.St.lookup abs
  by_cases h : liveAt t x.pid = some true <;> simp [h]

/-- **Delete refines `Formal.Cap.Step.delete`.** When `step` answers `Ok` to
    `Delete`, the specification `cap_delete` takes the abstract state before
    to the abstract state after; on an error, nothing changed. -/
theorem delete_refines (P : Formal.Cap.Plat) (M : Nat → Formal.Caps) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hd : Std.U32)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (hrun : base.ipc.th c.val = .running)
    (hstep : capabilities.core.step.step t clock c (.Delete hd) = ok (r, t', clock')) :
    (r = .Ok () → Formal.Cap.Step P (abs M kd base t clock) (abs M kd base t' clock')) ∧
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
          have hv1 : Valid t1 { pid := c, handle := hd } := ⟨by rw [live1]; exact hc, hh.1, hh.2⟩
          have hlook : (abs M kd base t clock).lookup ⟨c.val, hd.val⟩ = some (absCap kd k) := by
            rw [abs_lookup]; simp [hc, hk]
          have hpost : abs M kd base t2 n =
              Formal.Cap.deletePost (abs M kd base t clock) ⟨c.val, hd.val⟩ (absCap kd k) := by
            unfold Formal.Cap.deletePost Formal.Cap.St.tick Formal.Cap.St.put Formal.Cap.St.mapCaps abs
            simp only [checked_add_some ho]
            congr 1
            funext q
            rw [live2, live1]
            by_cases hq : liveAt t q = some true
            · simp only [hq, if_true, Option.map]
              congr 1; congr 1; funext i
              rw [cell2, cell1]
              by_cases hqi : q = c.val ∧ i = hd.val
              · simp [hv1, hqi]
              · simp only [hv1, true_and, hqi, if_false]
                cases cell t q i <;> (simp [absCap_rp, absSlot]; try rfl)
            · simp [hq]
          refine ⟨fun _ => hpost ▸ Formal.Cap.Step.delete _ c.val hd.val _ hlook hrun, fun e => absurd rfl e⟩
    · simp only [hh, decide_false] at hstep
      simp at hstep
      obtain ⟨rfl, rfl, rfl⟩ := hstep
      exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩
  · simp only [hc, decide_false] at hstep
    simp at hstep
    obtain ⟨rfl, rfl, rfl⟩ := hstep
    exact ⟨fun e => (by cases e), fun _ => ⟨rfl, rfl⟩⟩

/-- The class masks admit every capability: the one check `Lands` makes that
    the capability core does not. Until the core checks a destination class
    mask itself, the refinement of the calls that fill a slot assumes it. -/
def MasksAdmit (P : Formal.Cap.Plat) (M : Nat → Formal.Caps) (kd : Std.U8 → Formal.Cap.Kind) : Prop :=
  ∀ p (k : Cap), Formal.has (M p) (P.classOf k.object.val (kd k.kind)) = true

/-- **Move refines `Formal.Cap.Step.move`**, on a platform with 4096 slots per
    table whose class masks admit every capability. When `step` answers `Ok`
    to `Move`, the specification `cap_move` takes the abstract state before
    to the abstract state after; on an error, nothing changed. -/
theorem move_refines (P : Formal.Cap.Plat) (M : Nat → Formal.Caps) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c hs hd : Std.U32)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (hslots : P.slots = 4096) (hadmit : MasksAdmit P M kd)
    (hrun : base.ipc.th c.val = .running)
    (hstep : capabilities.core.step.step t clock c (.Move hs hd) = ok (r, t', clock')) :
    (r = .Ok () → Formal.Cap.Step P (abs M kd base t clock) (abs M kd base t' clock')) ∧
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
          simp only [lift, bind_tc_ok] at hstep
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
            have hv1 : Valid t1 { pid := c, handle := hs } := ⟨by rw [live1]; exact hc, hhs.1, hhs.2⟩
            have hv2 : Valid t2 { pid := c, handle := hd } :=
              ⟨by rw [live2, live1]; exact hc, hhd.1, hhd.2⟩
            have hne' : hs.val ≠ hd.val := fun e => hne (UScalar.eq_of_val_eq e)
            have hlook : (abs M kd base t clock).lookup ⟨c.val, hs.val⟩ = some (absCap kd k) := by
              rw [abs_lookup]; simp [hc, hk]
            have hlands : Formal.Cap.Lands P (abs M kd base t clock) ⟨c.val, hd.val⟩
                (P.classOf (absCap kd k).obj (absCap kd k).kind) := by
              refine ⟨M c.val, ?_, hhd.1, by rw [hslots]; exact hhd.2, ?_, hadmit c.val k⟩
              · simp [Formal.Cap.St.maskOf, abs, hc]
              · rw [abs_lookup]; simp [hc, hd0]
            have hpost : abs M kd base t3 n =
                Formal.Cap.movePost (abs M kd base t clock) ⟨c.val, hs.val⟩ ⟨c.val, hd.val⟩ (absCap kd k) := by
              unfold Formal.Cap.movePost Formal.Cap.St.tick Formal.Cap.St.put Formal.Cap.St.mapCaps abs
              simp only [checked_add_some ho]
              congr 1
              funext q
              rw [live3, live2, live1]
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
            refine ⟨fun _ => hpost ▸ Formal.Cap.Step.move _ c.val hs.val _ hd.val hlook hlands hrun,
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

#print axioms delete_refines
#print axioms move_refines

end NonosExtraction.CapCoreRefines

