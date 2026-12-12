/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.


The write rule of a Linux box (F-16), on the extracted code of
userland/capsule_linux/src/linux/boxed/folders.rs: `under` and `may_write`
are the functions of the model `Formal.Agent.Box` (Box/Path.lean), so the
box theorems proved there hold of the Rust write check.

- `under_refines`: `under` is the model `under`, given that the library
  `starts_with` is the prefix test (`StartsWithIsPrefix`);
- `may_write_refines`: `may_write` is the model `mayWrite`, given also that
  the library `any` over a slice asks its predicate of each element
  (`AnyIsAny`);
- `rust_write_own`: a write the Rust check allows for a box the model
  parses is under one of OWN and under a folder the box names.

What these do not say: that `folder` is the model `folder` (Aeneas does not
translate the `OWN` constant it reads); that every write asks `may_write`.
-/

import NonosExtraction.BoxRules
import Formal.Agent.BoxRules

open Aeneas Aeneas.Std Result
open nonos_x_box_rules

set_option linter.hashCommand false

namespace NonosExtraction.BoxRulesRefinement

/-- The bytes of a slice, as the model holds them. -/
def nums (s : Slice Std.U8) : List Nat := s.val.map (·.val)

/-- What the library `starts_with` on bytes is taken to compute. -/
def StartsWithIsPrefix : Prop := ∀ a b : Slice Std.U8,
  core.slice.Slice.starts_with core.cmp.PartialEqU8 a b = ok ((nums b).isPrefixOf (nums a))

/-- What the library `any` over a slice is taken to compute, for a closure
    that keeps its state and answers `p`. -/
def AnyIsAny : Prop := ∀ {T F : Type} (inst : core.ops.function.FnMut F T Bool)
  (s : Slice T) (f : F) (p : T → Bool), (∀ x, inst.call_mut f x = ok (p x, f)) →
  ∃ it, core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.any inst ⟨s, 0⟩ f
    = ok (s.val.any p, it)

theorem under_refines (hs : StartsWithIsPrefix) (path folder : Slice Std.U8) :
    under path folder = ok (Formal.Agent.Box.under (nums path) (nums folder)) := by
  simp only [under, boxed.folders.under, Formal.Agent.Box.under, hs path folder, bind_tc_ok]
  by_cases hp : (nums folder).isPrefixOf (nums path) = true
  · obtain ⟨t, ht⟩ := List.isPrefixOf_iff_prefix.mp hp
    have hd : (nums path).drop (nums folder).length = t := by rw [← ht]; simp
    have hg : (path.val[(Slice.len folder).val]?).map (·.val) = t.head? := by
      rw [← List.getElem?_map]
      change (nums path)[(Slice.len folder).val]? = _
      rw [← ht]; simp [nums, Slice.len, List.getElem?_append_right]; cases t <;> rfl
    simp only [hp, hd, Bool.true_and, core.slice.Slice.get,
      core.slice.index.Usize.get, Slice.getElem?_Usize_eq, bind_tc_ok]
    rcases hx : path.val[(Slice.len folder).val]? with _ | x
    · rw [hx] at hg; cases t <;> simp_all
    · rw [hx] at hg
      cases t with
      | nil => simp at hg
      | cons c t' =>
        simp only [Option.map_some, List.head?_cons, Option.some.injEq] at hg
        subst hg
        simp only [if_true]
        split
        · rfl
        · rename_i hne
          have : x.val ≠ 47 := fun h => hne (UScalar.eq_of_val_eq h)
          simp [Formal.Agent.Box.SLASH, this]
  · simp [hp]

/-- The bytes of a held folder, as the model holds them. -/
def numsV (v : alloc.vec.Vec Std.U8) : List Nat := v.val.map (·.val)

theorem may_write_refines (hs : StartsWithIsPrefix) (ha : AnyIsAny)
    (held : Slice (alloc.vec.Vec Std.U8)) (path : Slice Std.U8) :
    may_write held path = ok (Formal.Agent.Box.mayWrite (held.val.map numsV) (nums path)) := by
  obtain ⟨it, h⟩ := ha boxed.folders.may_write.closure.Insts.CoreOpsFunctionFnMutTupleSharedVecU8Bool
    held path (fun v => Formal.Agent.Box.under (nums path) (numsV v)) (fun v => by
      simp only [boxed.folders.may_write.closure.Insts.CoreOpsFunctionFnMutTupleSharedVecU8Bool.call_mut]
      have hu := under_refines hs path (alloc.vec.Vec.deref v)
      simp only [under] at hu
      simp only [hu, bind_tc_ok]
      rfl)
  simp only [may_write, boxed.folders.may_write, core.slice.Slice.iter, bind_tc_ok, h,
    Formal.Agent.Box.mayWrite, List.any_map]
  rfl

/-- A write the Rust check allows, for the folders of a box the model
    parses, is under one of OWN and under a folder the box names. -/
theorem rust_write_own {dlist : List Formal.Agent.Box.Bytes → Option Formal.Agent.Box.Bytes}
    {sortDedup : List Formal.Agent.Box.Bytes → List Formal.Agent.Box.Bytes}
    (hs : StartsWithIsPrefix) (ha : AnyIsAny) (hk : Formal.Agent.Box.SortKeeps sortDedup)
    {w : Formal.Agent.Box.Bytes} {b : Formal.Agent.Box.BoxPolicy}
    (h : Formal.Agent.Box.parse dlist sortDedup w = some b)
    (held : Slice (alloc.vec.Vec Std.U8)) (hf : held.val.map numsV = b.folders)
    (path : Slice Std.U8) (hw : may_write held path = ok true) :
    ∃ f ∈ b.folders, Formal.Agent.Box.under (nums path) f = true ∧
      ∃ o ∈ Formal.Agent.Box.OWN, Formal.Agent.Box.under (nums path) o = true := by
  rw [may_write_refines hs ha, hf] at hw
  exact Formal.Agent.Box.box_write_own hk h (by injection hw)

#print axioms under_refines
#print axioms may_write_refines
#print axioms rust_write_own

end NonosExtraction.BoxRulesRefinement
