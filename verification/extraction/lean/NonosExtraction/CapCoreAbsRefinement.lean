/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The tables of the core read as the state of the specification (`abs`), on the views of
the extracted code of `src/capabilities/core`. A slot the core can name (a
`u32` table and handle) holds, in the specification, its cell capability
read field by field as numbers; a live table is a process with that table
class mask; the clock is the clock of the specification. What the core does not
hold (the kind of each object as the specification names it, objects, IPC, memory
and scheduling) comes from the parameters `kd` and `base`, the same on both
sides of a step.

Derivation agrees on both sides (`desc_abs_iff`): a slot is derived from `a`
in the specification exactly when the parent of its cell fields lead to `a`.
-/

import NonosExtraction.CapCoreDescSetRefinement
import Formal.Cap.StepAsLife

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- A slot reference as the slot of the specification. -/
def absSlot (s : SlotRef) : Formal.Cap.Slot := ⟨s.pid.val, s.handle.val⟩

theorem absSlot_inj {a b : SlotRef} (h : absSlot a = absSlot b) : a = b := by
  apply key_inj
  simp only [absSlot, Formal.Cap.Slot.mk.injEq] at h
  simp [key, h.1, h.2]

/-- A capability as the capability of the specification, `kd` naming its kind. -/
def absCap (kd : Std.U8 → Formal.Cap.Kind) (k : Cap) : Formal.Cap.Cap where
  obj := k.object.val
  kind := kd k.kind
  rights := k.rights.val
  badge := k.badge.val
  parent := k.parent.map absSlot
  born := k.born.val

/-- The slot of `u32` table `p` and handle `h`, as the core names it. -/
def refOf (p h : Nat) (_hp : p < 2 ^ 32) (_hh : h < 2 ^ 32) : SlotRef :=
  ⟨⟨BitVec.ofNat 32 p⟩, ⟨BitVec.ofNat 32 h⟩⟩

theorem refOf_pid (p h : Nat) (hp : p < 2 ^ 32) (hh : h < 2 ^ 32) :
    (refOf p h hp hh).pid.val = p := by
  show (BitVec.ofNat 32 p).toNat = p
  rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt hp]

theorem refOf_handle (p h : Nat) (hp : p < 2 ^ 32) (hh : h < 2 ^ 32) :
    (refOf p h hp hh).handle.val = h := by
  show (BitVec.ofNat 32 h).toNat = h
  rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt hh]

theorem absSlot_refOf (p h : Nat) (hp : p < 2 ^ 32) (hh : h < 2 ^ 32) :
    absSlot (refOf p h hp hh) = ⟨p, h⟩ := by
  simp only [absSlot, refOf_pid, refOf_handle]

/-- The capability at table `p`, handle `h`: the cell, where the core can
    name the slot. -/
def cellN (t : Tables) (p h : Nat) : Option Cap :=
  if hp : p < 2 ^ 32 then if hh : h < 2 ^ 32 then cell t (refOf p h hp hh) else none else none

theorem cellN_absSlot (t : Tables) (s : SlotRef) : cellN t s.pid.val s.handle.val = cell t s := by
  have hp : s.pid.val < 2 ^ 32 := s.pid.hBounds
  have hh : s.handle.val < 2 ^ 32 := s.handle.hBounds
  unfold cellN
  rw [dif_pos hp, dif_pos hh]
  congr 1
  exact absSlot_inj (by rw [absSlot_refOf]; rfl)

/-- Table `p` is live. -/
def liveN (t : Tables) (p : Nat) : Bool :=
  if p < 2 ^ 32 then match t.val[p]? with | some T => T.live | none => false else false

/-- Table `p` class mask, 0 outside the tables. -/
def maskN (t : Tables) (p : Nat) : Formal.Caps :=
  match t.val[p]? with | some T => T.mask.val | none => 0

/-- **The core tables and clock as the specification state.** -/
def abs (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) :
    Formal.Cap.St :=
  { base with
    procs := fun p => if liveN t p then
      some { mask := maskN t p, table := fun h => (cellN t p h).map (absCap kd) } else none
    clock := clock.val }

theorem cell_live {t : Tables} {s : SlotRef} (hc : cell t s ≠ none) :
    (match t.val[s.pid.val]? with | some T => T.live | none => false) = true := by
  unfold cell at hc
  split at hc
  · rename_i T e
    rw [e]; split at hc
    · rename_i hv; exact hv.1
    · exact absurd rfl hc
  · exact absurd rfl hc

theorem cellN_live {t : Tables} {p h : Nat} (hc : cellN t p h ≠ none) : liveN t p = true := by
  unfold cellN at hc
  split at hc
  · rename_i hp
    split at hc
    · rename_i hh
      have := cell_live hc
      rw [refOf_pid] at this
      unfold liveN; rw [if_pos hp]; exact this
    · exact absurd rfl hc
  · exact absurd rfl hc

theorem lookup_abs (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables)
    (c : Std.U64) (x : Formal.Cap.Slot) :
    (abs kd base t c).lookup x = (cellN t x.pid x.handle).map (absCap kd) := by
  unfold Formal.Cap.St.lookup abs
  simp only
  split
  · rfl
  · rename_i hl
    cases e : cellN t x.pid x.handle with
    | none => rfl
    | some k => exact absurd (cellN_live (by rw [e]; simp)) hl

theorem lookup_abs_slot (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables)
    (c : Std.U64) (s : SlotRef) :
    (abs kd base t c).lookup (absSlot s) = (cell t s).map (absCap kd) := by
  rw [lookup_abs]; exact congrArg _ (cellN_absSlot t s)

theorem exists_ref {t : Tables} {p h : Nat} (hc : cellN t p h ≠ none) :
    ∃ s, absSlot s = ⟨p, h⟩ ∧ cellN t p h = cell t s := by
  unfold cellN at hc ⊢
  split at hc
  · rename_i hp
    split at hc
    · rename_i hh
      exact ⟨refOf p h hp hh, absSlot_refOf p h hp hh, by rw [dif_pos hp, dif_pos hh]⟩
    · exact absurd rfl hc
  · exact absurd rfl hc

/-- The derivation of the specification, extended by one parent link. -/
theorem desc_snoc {s : Formal.Cap.St} {x y a : Formal.Cap.Slot} {k : Formal.Cap.Cap}
    (h : Formal.Cap.Desc s x y) (hk : s.lookup y = some k) (hp : k.parent = some a) :
    Formal.Cap.Desc s x a := by
  induction h with
  | child h1 h2 => exact Formal.Cap.Desc.trans h1 h2 (Formal.Cap.Desc.child hk hp)
  | trans h1 h2 _ ih => exact Formal.Cap.Desc.trans h1 h2 (ih hk)

theorem desc_of_descV (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables)
    (c : Std.U64) {y a : SlotRef} (h : DescV t y a) :
    Formal.Cap.Desc (abs kd base t c) (absSlot y) (absSlot a) := by
  have hl : ∀ z b, parV t z = some b → ∃ k, (abs kd base t c).lookup (absSlot z) = some k ∧
      k.parent = some (absSlot b) := by
    intro z b hz
    unfold parV at hz
    cases e : cell t z with
    | none => rw [e] at hz; cases hz
    | some k =>
      rw [e] at hz
      exact ⟨absCap kd k, by rw [lookup_abs_slot, e]; rfl, by simp [absCap, show k.parent = some b from hz]⟩
  induction h with
  | child hz =>
    obtain ⟨k, hk, hp⟩ := hl _ _ hz
    exact Formal.Cap.Desc.child hk hp
  | up _ hz ih =>
    obtain ⟨k, hk, hp⟩ := hl _ _ hz
    exact desc_snoc ih hk hp

theorem descV_of_desc (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables)
    (c : Std.U64) {x a' : Formal.Cap.Slot} (h : Formal.Cap.Desc (abs kd base t c) x a') :
    ∀ a, a' = absSlot a → ∃ y, x = absSlot y ∧ DescV t y a := by
  have hl : ∀ z k b', (abs kd base t c).lookup z = some k → k.parent = some b' →
      ∃ y b, z = absSlot y ∧ b' = absSlot b ∧ parV t y = some b := by
    intro z k b' hz hp
    rw [lookup_abs] at hz
    obtain ⟨y, hy, hcy⟩ := exists_ref (t := t) (p := z.pid) (h := z.handle)
      (by intro e; rw [e] at hz; cases hz)
    rw [hcy] at hz
    cases e : cell t y with
    | none => rw [e] at hz; cases hz
    | some k0 =>
      rw [e] at hz
      simp only [Option.map_some, Option.some.injEq] at hz
      subst hz
      simp only [absCap, Option.map_eq_some_iff] at hp
      obtain ⟨b, hb, rfl⟩ := hp
      refine ⟨y, b, by rw [hy], rfl, ?_⟩
      unfold parV; rw [e]; exact hb
  induction h with
  | child hz hp =>
    intro a ha
    obtain ⟨y, b, rfl, hb, hyb⟩ := hl _ _ _ hz hp
    rw [ha] at hb
    exact ⟨y, rfl, DescV.child (absSlot_inj hb ▸ hyb)⟩
  | trans hz hp _ ih =>
    intro a ha
    obtain ⟨y, b, rfl, hb, hyb⟩ := hl _ _ _ hz hp
    obtain ⟨z, hz', hza⟩ := ih a ha
    rw [hb] at hz'
    rw [absSlot_inj hz'] at hyb
    exact ⟨y, rfl, descV_trans (DescV.child hyb) hza⟩

/-- **Derivation agrees on both sides.** -/
theorem desc_abs_iff (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables)
    (c : Std.U64) (y a : SlotRef) :
    Formal.Cap.Desc (abs kd base t c) (absSlot y) (absSlot a) ↔ DescV t y a := by
  constructor
  · intro h
    obtain ⟨y', hy, hd⟩ := descV_of_desc kd base t c h a rfl
    rw [absSlot_inj hy]; exact hd
  · exact desc_of_descV kd base t c

end NonosExtraction.CapCoreView
