/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`links::parent_of`, `links::link` and `links::unlink`, on the extracted code
of `src/capabilities/core/links.rs`: each never fails, changes no capability,
and changes the index as stated.
-/

import NonosExtraction.CapCoreLinksRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

deriving instance DecidableEq for capabilities.core.types.SlotRef

namespace NonosExtraction.CapCoreView

/-- The parent of the capability at `s`, read where `s` has an index entry. -/
def parentV (t : Tables) (s : SlotRef) : Option SlotRef :=
  match t.val[s.pid.val]? with
  | some T => if addrB t s then ((T.slots.val[s.handle.val]?).join).bind (·.parent) else none
  | none => none

theorem parent_of_spec (t : Tables) (s : SlotRef) :
    capabilities.core.links.parent_of t s ⦃ r => r = parentV t s ⦄ := by
  unfold capabilities.core.links.parent_of parentV
  rw [addressable_spec]; simp only [bind_tc_ok]
  cases e : t.val[s.pid.val]? with
  | none => simp [addrB, e]
  | some T =>
    have hl : s.pid.val < t.length := (List.getElem?_eq_some_iff.mp e).1
    have hT : t.val[s.pid.val] = T := (List.getElem?_eq_some_iff.mp e).2
    simp only
    by_cases ha : addrB t s = true
    · simp only [ha, if_true, lift, bind_tc_ok]
      rw [idx_eq t _ (by rw [cast_u32_usize]; exact hl)]
      simp only [bind_tc_ok, core.option.OptionShared0T.copied]
      step as ⟨o, ho1, ho2⟩
      subst ho1
      simp only [cast_u32_usize, hT]
      clear ho2
      rcases hq : T.slots.val[s.handle.val]? with _ | _ | c <;>
        simp_all [alloc.vec.Vec.deref, core.option.OptionOption.flatten,
          core.option.Option.Insts.CoreOpsTry_traitTry.branch,
          core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual]
    · simp [ha]

theorem parent_of_eq (t : Tables) (s : SlotRef) :
    capabilities.core.links.parent_of t s = ok (parentV t s) := by
  obtain ⟨r, hr, he⟩ := WP.spec_imp_exists (parent_of_spec t s)
  rw [hr, he]

theorem opt_eq (a b : Option SlotRef) :
    core.option.Option.Insts.CoreCmpPartialEqOption.eq
      capabilities.core.types.SlotRef.Insts.CoreCmpPartialEqSlotRef a b = ok (decide (a = b)) := by
  unfold core.option.Option.Insts.CoreCmpPartialEqOption.eq
  rcases a with _ | ⟨ap, ah⟩ <;> rcases b with _ | ⟨bp, bh⟩ <;>
    simp [capabilities.core.types.SlotRef.Insts.CoreCmpPartialEqSlotRef.eq]
  split <;> simp_all

/-- `link` on the views: `x` put at the head of the child list of its parent. -/
noncomputable def linkV (t : Tables) (x : SlotRef) : Tables :=
  match parentV t x with
  | none => t
  | some p =>
    if addrB t p then
      let l := lnk t p
      let t1 := setLink t x { lnk t x with next := l.first, prev := none }
      let t2 := match l.first with
        | none => t1
        | some h => setLink t1 h { lnk t1 h with prev := some x }
      setLink t2 p { lnk t2 p with first := some x }
    else t

theorem link_eq (t : Tables) (x : SlotRef) :
    capabilities.core.links.link t x = ok (linkV t x) := by
  unfold capabilities.core.links.link linkV
  rw [parent_of_eq]; simp only [bind_tc_ok]
  cases parentV t x with
  | none => rfl
  | some p =>
    simp only [addressable_spec, bind_tc_ok]
    split
    · simp only [at_spec, put_link_spec, bind_tc_ok]
      cases (lnk t p).first <;> simp
    · rfl

/-- `unlink` on the views: `x` taken out of the child list of its parent. -/
noncomputable def unlinkV (t : Tables) (x : SlotRef) : Tables :=
  let l := lnk t x
  let t1 := match l.next with
    | none => t
    | some n => setLink t n { lnk t n with prev := l.prev }
  let t2 := match l.prev with
    | none => match parentV t1 x with
      | none => t1
      | some p => if (lnk t1 p).first = some x then setLink t1 p { lnk t1 p with first := l.next }
          else t1
    | some pr => setLink t1 pr { lnk t1 pr with next := l.next }
  setLink t2 x { lnk t2 x with next := none, prev := none }

theorem unlink_eq (t : Tables) (x : SlotRef) :
    capabilities.core.links.unlink t x = ok (unlinkV t x) := by
  unfold capabilities.core.links.unlink unlinkV
  simp only [at_spec, bind_tc_ok]
  rcases hn : (lnk t x).next with _ | n <;> rcases hp : (lnk t x).prev with _ | pr <;>
    simp only [put_link_spec, parent_of_eq, opt_eq, bind_tc_ok] <;>
    (try split) <;> (try split) <;> simp_all

/-- **Neither changes a capability.** -/
theorem cell_linkV (t : Tables) (x y : SlotRef) : cell (linkV t x) y = cell t y := by
  unfold linkV
  split
  · rfl
  · split
    · simp only [cell_setLink]
      split <;> simp [cell_setLink]
    · rfl

theorem cell_unlinkV (t : Tables) (x y : SlotRef) : cell (unlinkV t x) y = cell t y := by
  unfold unlinkV
  simp only [cell_setLink]
  split <;> split <;> (try split) <;> (try split) <;> simp [cell_setLink]

end NonosExtraction.CapCoreView
