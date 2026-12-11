/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The capability core refines the specification in every reachable state**,
on the extracted code of `src/capabilities/core`. `Good` collects what the
refinement needs of a state: the core invariant, at most 4,096 slots per
table (`Table::new`), at most 2^32 tables (pids are `u32`), and every
capability class the one the platform names. Fresh tables are `Good`
(`fresh_good`), every call keeps `Good` (`step_good`), and from a `Good`
state every call refines `Formal.Cap.Step` and leaves a `Good` state
(`step_refines_good`), on a 64-bit `usize`. So every call of every run that
starts from fresh tables refines the specification, with no premise left on
the state.
-/

import NonosExtraction.CapCoreInvStepRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

structure Good (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (t : Tables) : Prop where
  inv : CoreInv t
  rows : ∀ T ∈ t.val, T.slots.length ≤ 4096
  tables : t.length ≤ 2 ^ 32
  classes : ClassesNamed P kd t

theorem Good.fits {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} {t : Tables}
    (G : Good P kd t) (h64 : System.Platform.numBits = 64) : 2 * total t + 2 ≤ Usize.max :=
  slots_fit t h64 G.tables G.rows

theorem classes_from {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} {t u : Tables}
    (hc : ClassesNamed P kd t) (hf : CellsFrom t u) : ClassesNamed P kd u := by
  intro y k hk
  obtain ⟨y', k', hk', e1, e2, e3⟩ := hf y k hk
  rw [e1, e2, e3]; exact hc y' k' hk'

/-- **Every call keeps a state `Good`.** -/
theorem step_good (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (t : Tables)
    (clock : Std.U64) (c : Std.U32) (call : capabilities.core.types.Call) (G : Good P kd t)
    (h64 : System.Platform.numBits = 64) :
    capabilities.core.step.step t clock c call ⦃ r => Good P kd r.2.1 ⦄ := by
  apply WP.spec_mono (step_inv t clock c call G.inv (G.fits h64))
  rintro r ⟨I, hs, hf⟩
  exact ⟨I, rows_bound_shape hs G.rows, by rw [hs.1]; exact G.tables, classes_from G.classes hf⟩

/-- **From a `Good` state every call refines the specification.** -/
theorem step_refines_good (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c : Std.U32)
    (call : capabilities.core.types.Call) (G : Good P kd t) (h64 : System.Platform.numBits = 64)
    (hslots : P.slots = 4096) (hkd : KindsNamed kd)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val) :
    capabilities.core.step.step t clock c call ⦃ r =>
      (r.1 = .Ok () → ∃ s', Formal.Cap.Step P (abs kd base t clock) s' ∧
        s'.procs = (abs kd base r.2.1 r.2.2).procs ∧ s'.clock = r.2.2.val) ∧
      (r.1 ≠ .Ok () → r.2 = (t, clock)) ∧ Good P kd r.2.1 ⦄ := by
  apply WP.spec_mono (spec_and (step_refines P kd base t clock c call hslots G.rows G.classes hkd
    G.inv.idx G.inv.parAddr G.inv.cover (G.fits h64) hacts) (step_good P kd t clock c call G h64))
  rintro r ⟨⟨h1, h2⟩, h3⟩
  exact ⟨h1, h2, h3⟩

/-- Tables as `Table::new` makes them: every slot empty, every index entry
    `NONE`, as many entries as slots, within the bounds. -/
structure Fresh (t : Tables) : Prop where
  empty : ∀ T ∈ t.val, ∀ i : Nat, (T.slots.val[i]?).join = none
  links : ∀ T ∈ t.val, ∀ l ∈ T.links.val, l = capabilities.core.links.Link.NONE
  len : ∀ T ∈ t.val, T.slots.length ≤ T.links.length
  rows : ∀ T ∈ t.val, T.slots.length ≤ 4096
  tables : t.length ≤ 2 ^ 32

theorem fresh_cell {t : Tables} (F : Fresh t) (y : SlotRef) : cell t y = none := by
  unfold cell
  cases e : t.val[y.pid.val]? with
  | none => rfl
  | some T =>
    simp only
    split
    · exact F.empty T (List.mem_of_getElem? e) _
    · rfl

theorem fresh_lnk {t : Tables} (F : Fresh t) (y : SlotRef) :
    lnk t y = capabilities.core.links.Link.NONE := by
  unfold lnk
  cases e : t.val[y.pid.val]? with
  | none => rfl
  | some T =>
    simp only
    split
    · cases el : T.links.val[y.handle.val]? with
      | none => rfl
      | some l => exact F.links T (List.mem_of_getElem? e) l (List.mem_of_getElem? el)
    · rfl

/-- **Fresh tables are `Good`.** -/
theorem fresh_good (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) {t : Tables}
    (F : Fresh t) : Good P kd t := by
  have hp : ∀ y, parV t y = none := fun y => by unfold parV; rw [fresh_cell F]; rfl
  have hd : ∀ a b, ¬ DescV t a b := fun a b h => by
    obtain ⟨c, hc⟩ := descV_has_child h; rw [hp] at hc; cases hc
  refine ⟨⟨⟨fun q => ⟨[], ?_, List.nodup_nil, fun y => ?_⟩, fun y hy => ?_, fun y _ => ?_,
    fun y h => hd y y h⟩, fun y z hy => ?_, fun y hy => ?_⟩, F.rows, F.tables, ?_⟩
  · rw [fresh_lnk F]; simp only [capabilities.core.links.Link.NONE]; exact Sibs.nil none
  · rw [hp]; simp
  · exact absurd (fresh_cell F y) hy
  · rw [fresh_lnk F]; simp [capabilities.core.links.Link.NONE]
  · rw [hp] at hy; cases hy
  · unfold okB at hy; unfold addrB
    cases e : t.val[y.pid.val]? with
    | none => rw [e] at hy; cases hy
    | some T =>
      rw [e] at hy
      simp only [Bool.and_eq_true, decide_eq_true_eq] at hy ⊢
      have := F.len T (List.mem_of_getElem? e)
      exact ⟨hy.1.1, by omega⟩
  · intro y k hk; rw [fresh_cell F] at hk; cases hk

#print axioms fresh_good
#print axioms step_good
#print axioms step_refines_good

end NonosExtraction.CapCoreView
