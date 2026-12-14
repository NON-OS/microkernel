/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Making an object keeps the three vectors in step.** `make_len`: after
`core::make` (src/capabilities/core/make.rs), as Aeneas extracted it,
`SameLen` still holds. It writes the tables only through `create`, which
puts one slot (`create_len`, from `shape_putV`), and leaves the owner and
member vectors. `owned_ok`: under `SameLen`, `Held::owned` returns, so
the owner check that opens `make` and `close` never fails.
-/
import NonosExtraction.LenRunRefinement
import NonosExtraction.CapCoreShapeRefinement
import NonosExtraction.CapCoreIpcQueueRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem create_len (t : Tables) (clock : Std.U64) (c dst : Std.U32) (o : Std.U64)
    (k cl : Std.U8) (rt : Std.U16) r (t1 : Tables) (c1 : Std.U64)
    (e : capabilities.core.create.create t clock c dst o k cl rt = ok (r, t1, c1)) :
    t1.length = t.length := by
  unfold capabilities.core.create.create at e
  obtain ⟨_, -, e⟩ := bind_ok_inv e
  obtain ⟨cf, -, e⟩ := bind_ok_inv e
  cases cf with
  | Continue _ =>
    obtain ⟨o', -, e⟩ := bind_ok_inv e
    cases o' with
    | none => cases e; rfl
    | some n =>
      rw [put_spec] at e; simp only [bind_tc_ok] at e; cases e
      exact (shape_putV _ _ _).1
  | Break _ => obtain ⟨_, -, e⟩ := bind_ok_inv e; cases e; rfl

theorem root_len (t : Tables) (clock : Std.U64) (pid dst : Std.U32) (id : Std.U64) (kind : Std.U8)
    r (t1 : Tables) (c1 : Std.U64)
    (e : capabilities.core.make_steps.root t clock pid dst id kind = ok (r, t1, c1)) :
    t1.length = t.length := by
  unfold capabilities.core.make_steps.root at e
  obtain ⟨o, -, e⟩ := bind_ok_inv e
  cases o with
  | none => cases e; rfl
  | some rights =>
    obtain ⟨⟨r0, t2, c2⟩, ec, e⟩ := bind_ok_inv e
    rw [← create_len _ _ _ _ _ _ _ _ _ _ _ ec]
    cases r0 <;> cases e <;> rfl

theorem place_len (h h' : Held) (pid dst : Std.U32) (id : Std.U64) (kind : Std.U8) r
    (hl : SameLen h) (e : capabilities.core.make.place h pid dst id kind = ok (r, h')) :
    SameLen h' := by
  unfold capabilities.core.make.place at e
  simp only [lift, alloc.vec.Vec.deref_mut, bind_tc_ok] at e
  obtain ⟨_, -, e⟩ := bind_ok_inv e
  obtain ⟨_, -, e⟩ := bind_ok_inv e
  obtain ⟨_, -, e⟩ := bind_ok_inv e
  obtain ⟨⟨r0, s1, c⟩, er, e⟩ := bind_ok_inv e
  have hs := root_len _ _ _ _ _ _ _ _ _ er
  unfold SameLen at *
  cases r0 with
  | Ok _ => cases e; exact ⟨hl.1.trans hs.symm, hl.2.trans hs.symm⟩
  | Err _ =>
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    cases e; exact ⟨hl.1.trans hs.symm, hl.2.trans hs.symm⟩

theorem make_len (h h' : Held) (pid : Std.U32) (key : Std.Usize) (kind : Std.U8) (dst : Std.U32) r
    (hl : SameLen h) (e : capabilities.core.make.make h pid key kind dst = ok (r, h')) :
    SameLen h' := by
  unfold capabilities.core.make.make at e
  dsimp only at e
  obtain ⟨b, -, e⟩ := bind_ok_inv e
  split at e
  · obtain ⟨o, -, e⟩ := bind_ok_inv e
    split at e
    · cases e; exact hl
    obtain ⟨r1, -, e⟩ := bind_ok_inv e
    cases r1 with
    | Err _ => cases e; exact hl
    | Ok _ =>
      by_cases hc : h.clock = core.num.U64.MAX
      · rw [if_pos hc] at e; cases e; exact hl
      rw [if_neg hc] at e
      obtain ⟨_, -, e⟩ := bind_ok_inv e
      obtain ⟨_, -, e⟩ := bind_ok_inv e
      obtain ⟨_, -, e⟩ := bind_ok_inv e
      obtain ⟨⟨p1, o1, q⟩, -, e⟩ := bind_ok_inv e
      cases p1 with
      | Ok id => exact place_len { h with objects := o1, quota := q } h' pid dst id kind r hl e
      | Err _ =>
        obtain ⟨⟨_, o2, i1, n, q1⟩, -, e⟩ := bind_ok_inv e
        obtain ⟨⟨p2, o3, q2⟩, -, e⟩ := bind_ok_inv e
        cases p2 with
        | Ok id =>
          exact place_len { h with objects := o3, quota := q2, ipc := i1, notes := n } h' pid dst id kind r hl e
        | Err _ => injection e with e; injection e with _ e; subst e; exact hl
  · cases e; exact hl

theorem owned_ok (h : Held) (pid : Std.U32) (key : Std.Usize) (hl : SameLen h) :
    ∃ b, h.owned pid key = ok b := by
  unfold capabilities.core.life.Held.owned
  simp only [lift, bind_tc_ok, alloc.vec.Vec.index_slice_index]
  split
  · rename_i hi
    rw [iu_eq _ _ hi]; simp only [bind_tc_ok]
    split
    · rw [iu_eq _ _ (by unfold SameLen at hl; scalar_tac)]; exact ⟨_, rfl⟩
    · exact ⟨_, rfl⟩
  · exact ⟨_, rfl⟩

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.create_len
#print axioms NonosExtraction.SpaceMember.root_len
#print axioms NonosExtraction.SpaceMember.place_len
#print axioms NonosExtraction.SpaceMember.make_len
#print axioms NonosExtraction.SpaceMember.owned_ok
