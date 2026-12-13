/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**One Delete of `core::mask::narrow` is one specification step.**
On tables whose abstraction is `maskSetPost s pid m`, the kernel Delete of
a slot is `Step.delete` from `s`, and the abstraction of what it leaves is
`maskSetPost` of that step post state (`mask_delete`, through
`abs_after_delete`). `shut_out_spec`: the kernel `shut_out` is the negation
of the specification `has`. `admit_rest`: past the end of a row, every
capability of it is one the loop already found admitted.
-/

import NonosExtraction.CapCoreDelChainRefinement

open Aeneas Aeneas.Std Result NonosExtraction.CapCoreView Formal.Cap nonos_m_capabilities_core_step

set_option linter.unusedSimpArgs false

namespace NonosExtraction.CapCoreMask

theorem abs_after_delete (kd : Std.U8 → Formal.Cap.Kind) (s : St) (t u : Tables) (c c2 : Std.U64)
    (pid : Std.U32) (x : SlotRef) (k : CapCoreView.Cap) (m : Formal.Caps)
    (hm : abs kd s t c = maskSetPost s pid.val m)
    (hc : ∀ y, cell u y = if y = x then none else (cell t y).map (repoint x k.parent))
    (hr : SameRows t u) (hclk : c2.val = c.val + 1) :
    abs kd (deletePost s (absSlot x) (absCap kd k)) u c2 =
      maskSetPost (deletePost s (absSlot x) (absCap kd k)) pid.val m := by
  rw [abs_reparent_put kd _ c c2 hc hr]
  have hp : (abs kd (deletePost s (absSlot x) (absCap kd k)) t c).procs = (maskSetPost s pid.val m).procs := by
    rw [← hm]; rfl
  have hcl : c.val = s.clock := by have := congrArg St.clock hm; simpa [CapCoreView.abs, maskSetPost] using this
  have hA : CapCoreView.abs kd (deletePost s (absSlot x) (absCap kd k)) t c =
      maskSetPost { deletePost s (absSlot x) (absCap kd k) with procs := s.procs, clock := s.clock } pid.val m := by
    have e : CapCoreView.abs kd (deletePost s (absSlot x) (absCap kd k)) t c =
        { deletePost s (absSlot x) (absCap kd k) with procs := (maskSetPost s pid.val m).procs, clock := c.val } := by
      rw [← hp]; rfl
    rw [e, hcl]; rfl
  rw [hA, mapCaps_maskSetPost, put_maskSetPost]
  simp only [maskSetPost, deletePost, cancelled, St.tick, St.mapCaps, St.put, Option.map_none]
  congr 1
  omega

/-- One Delete of `narrow`: on tables whose abstraction is `maskSetPost s pid m`,
    the kernel Delete of `slot` is `Step.delete` from `s`, and the abstraction of
    what it leaves is `maskSetPost` of the post state of that step. -/
theorem mask_delete (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (s : St) (t : Tables)
    (c : Std.U64) (pid slot : Std.U32) (k : CapCoreView.Cap) (m : Formal.Caps)
    (G : Good P kd t) (h64 : System.Platform.numBits = 64) (hlive : liveB t pid = true)
    (hk : cell t ⟨pid, slot⟩ = some k) (hclk : c.val + 1 ≤ U64.max)
    (hm : CapCoreView.abs kd s t c = maskSetPost s pid.val m) (ha : Acts s pid.val) :
    capabilities.core.step.step t c pid (.Delete slot) ⦃ r =>
      r.1 = .Ok () ∧ Good P kd r.2.1 ∧ SameRows t r.2.1 ∧ r.2.2.val = c.val + 1 ∧
      (∀ y, cell r.2.1 y = if y = ⟨pid, slot⟩ then none else (cell t y).map (repoint ⟨pid, slot⟩ k.parent)) ∧
      (∀ p hd, okB r.2.1 p hd = okB t p hd) ∧
      StepAs P s (deletePost s (absSlot ⟨pid, slot⟩) (absCap kd k)) (.delete pid.val slot.val) ∧
      CapCoreView.abs kd (deletePost s (absSlot ⟨pid, slot⟩) (absCap kd k)) r.2.1 r.2.2 =
        maskSetPost (deletePost s (absSlot ⟨pid, slot⟩) (absCap kd k)) pid.val m ⦄ := by
  have hA : Acts (CapCoreView.abs kd s t c) pid.val := by rw [hm]; exact acts_maskSetPost s _ _ m ha
  apply WP.spec_mono (step_delete P kd s t c pid slot k G h64 hlive hk hclk hA)
  rintro ⟨r, u, c2⟩ ⟨⟨hr, hc2, hcells, hrows, hok⟩, _, Gu⟩
  have hl : s.lookup (absSlot ⟨pid, slot⟩) = some (absCap kd k) := by
    rw [← lookup_maskSetPost s pid.val m, ← hm, lookup_abs_slot, hk]; rfl
  exact ⟨hr, Gu, hrows, hc2, hcells, hok, StepAs.delete s pid.val slot.val _ hl ha,
    abs_after_delete kd s t u c c2 pid ⟨pid, slot⟩ k m hm hcells hrows hc2⟩

theorem shut_out_spec (mask : Std.U64) (cls : Std.U8) :
    capabilities.core.mask.shut_out mask cls ⦃ b => b = !Formal.has mask.val cls.val ⦄ := by
  unfold capabilities.core.mask.shut_out
  split
  · rename_i hge
    simp only [WP.spec_ok]
    have : mask.val < 2 ^ cls.val := lt_of_lt_of_le mask.hBounds
      (Nat.pow_le_pow_right (by omega) (by scalar_tac))
    simp [Formal.has, Nat.testBit_lt_two_pow this]
  · rename_i hlt
    step*
    have h1 : i1.val = mask.val / 2 ^ cls.val % 2 := by
      rw [i1_post1, UScalar.val_and, i_post1, Nat.shiftRight_eq_div_pow]
      simp [Nat.and_one_is_mod]
    have hz : (i1 = 0#u64) ↔ i1.val = 0 := by
      constructor
      · intro e; rw [e]; rfl
      · intro e; exact UScalar.eq_of_val_eq (by rw [e]; rfl)
    simp only [Formal.has, Nat.testBit, Nat.shiftRight_eq_div_pow]
    by_cases h : mask.val / 2 ^ cls.val % 2 = 0
    · have : i1 = 0#u64 := hz.mpr (by omega)
      simp [this, Nat.one_and_eq_mod_two, h]
    · have : ¬ i1 = 0#u64 := fun e => h (by rw [← h1]; exact hz.mp e)
      simp [this, Nat.one_and_eq_mod_two]; omega

/-- `narrow` has reached tables `t` and clock `clock`: a chain of Deletes by `pid` from
    `s0` ends in a state `s` whose tables, with the mask of `pid` set to `m`,
    are those of the core, in which a running thread still acts on `pid`, which differs
    from `s0` only in tables, clock and IPC, which is `s0` when `g`, the count
    of Deletes, is 0, and whose waiters are those of `s0` with every waiter on
    a slot now empty woken. -/
def MReached (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (s0 : St) (t : Tables)
    (clock : Std.U64) (pid : Nat) (m : Formal.Caps) (g : Nat) : Prop :=
  ∃ s, DelChain P pid s0 s ∧ CapCoreView.abs kd s t clock = maskSetPost s pid m ∧ Acts s pid ∧
    SameBut s0 s ∧ (g = 0 → s = s0) ∧ (0 < g → s.ipc = cancelGone s s0.ipc)

theorem admit_rest {t2 : Tables} {pid : Std.U32} {t : capabilities.core.types.Table} {sl : Std.Usize}
    {m : Std.U64} (hT : t2.val[pid.val]? = some t) (hge : t.slots.val.length ≤ sl.val)
    (had : ∀ hd : Std.U32, hd.val < sl.val → ∀ k, cell t2 ⟨pid, hd⟩ = some k →
      Formal.has m.val k.class.val = true) :
    ∀ hd k, cell t2 ⟨pid, hd⟩ = some k → Formal.has m.val k.class.val = true := by
  intro hd k hk
  by_cases hlt : hd.val < sl.val
  · exact had hd hlt k hk
  · exfalso
    unfold cell at hk; rw [hT] at hk; dsimp only at hk
    split at hk
    · rw [List.getElem?_eq_none (by omega)] at hk; cases hk
    · cases hk

end NonosExtraction.CapCoreMask
