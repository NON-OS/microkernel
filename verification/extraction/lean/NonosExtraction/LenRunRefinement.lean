/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The member, owner and table vectors keep one length.** `SameLen`:
`Held` has one member list per table, the premise `open_member` takes,
and one owner per table, which `Held::owned` reads. `Held::new` starts
all three empty (src/capabilities/core/life.rs) and only `open` grows
them, together. `join_len`, `open_len` and `run_len` prove that
`member::join`, `life::open` and `life::run`, as Aeneas extracted them,
keep it; `run_len` under `Good`, the invariant of the tables every
refinement of a step takes, from which each step keeps the number of
tables (`step_inv`).
-/
import NonosExtraction.SpaceOpenRefinement
import NonosExtraction.CapCoreLifeRunRefinement
import NonosExtraction.SpaceJoinRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

def SameLen (h : Held) : Prop :=
  h.members.val.length = h.tables.val.length ∧ h.owners.val.length = h.tables.val.length

theorem join_len (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (hl : SameLen h)
    (hstep : capabilities.core.member.join h group key tid = ok h') : SameLen h' := by
  rcases join_shape h h' group key tid S hstep with rfl | ⟨-, v2, i2, w1, -, -, -, -, rfl⟩
  · exact hl
  unfold SameLen joinHeld at *
  simp only [alloc.vec.Vec.set, List.length_set]
  exact hl

theorem run_len (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (h h' : Held)
    (pid : Std.U32) (key : Std.Usize) (call : capabilities.core.types.Call)
    (res : core.result.Result Unit capabilities.core.waits.Refused)
    (G : Good P kd (tabs h)) (h64 : System.Platform.numBits = 64) (hl : SameLen h)
    (e : capabilities.core.life.run h pid key call = ok (res, h')) : SameLen h' := by
  unfold capabilities.core.life.run at e
  obtain ⟨b, -, e⟩ := bind_ok_inv e
  split at e
  · simp only [lift, bind_tc_ok] at e
    obtain ⟨⟨r, s1, i⟩, es, e⟩ := bind_ok_inv e
    have hs := (spec_of (step_inv _ h.clock pid call G.inv (G.fits h64)) es).2.1
    have hlen : s1.val.length = h.tables.val.length := hs.1
    unfold SameLen at *
    cases r with
    | Ok a =>
      obtain ⟨b1, -, e⟩ := bind_ok_inv e
      split at e
      · obtain ⟨⟨_, i1⟩, -, e⟩ := bind_ok_inv e
        obtain ⟨-, rfl⟩ := e
        exact ⟨hl.1.trans hlen.symm, hl.2.trans hlen.symm⟩
      · simp only [Result.ok.injEq, Prod.mk.injEq] at e; obtain ⟨-, rfl⟩ := e
        exact ⟨hl.1.trans hlen.symm, hl.2.trans hlen.symm⟩
    | Err x =>
      simp only at e; obtain ⟨-, rfl⟩ := e
      exact ⟨hl.1.trans hlen.symm, hl.2.trans hlen.symm⟩
  · simp only [Result.ok.injEq, Prod.mk.injEq] at e; obtain ⟨-, rfl⟩ := e; exact hl

theorem vresize_length {α : Type} (c : core.clone.Clone α) (v r : alloc.vec.Vec α) (n : Std.Usize)
    (x : α) (h : alloc.vec.Vec.resize c v n x = ok r) : r.val.length = n.val := by
  unfold alloc.vec.Vec.resize at h
  split at h
  · cases h; simp
  · obtain ⟨y, -, h⟩ := bind_ok_inv h; cases h; simp

theorem open_len (h h' : Held) (pid : Std.U32) (key : Std.Usize) (mask : Std.U64)
    (capacity : Std.Usize) (hl : SameLen h)
    (hstep : capabilities.core.life.open h pid key mask capacity = ok h') : SameLen h' := by
  unfold capabilities.core.life.open at hstep
  simp only [lift, bind_tc_ok] at hstep
  obtain ⟨⟨v, v1, v2⟩, ev, hstep⟩ := bind_ok_inv hstep
  have hv : v2.val.length = v.val.length ∧ v1.val.length = v.val.length := by
    split at ev
    · obtain ⟨n, -, ev⟩ := bind_ok_inv ev
      obtain ⟨v3, e3, ev⟩ := bind_ok_inv ev
      obtain ⟨v4, e4, ev⟩ := bind_ok_inv ev
      obtain ⟨v5, e5, ev⟩ := bind_ok_inv ev
      simp only [Result.ok.injEq, Prod.mk.injEq] at ev; obtain ⟨rfl, rfl, rfl⟩ := ev
      rw [vresize_length _ _ _ _ _ e5, vresize_length _ _ _ _ _ e4, vresize_length _ _ _ _ _ e3]
      exact ⟨rfl, rfl⟩
    · simp only [Result.ok.injEq, Prod.mk.injEq] at ev; obtain ⟨rfl, rfl, rfl⟩ := ev; exact hl
  obtain ⟨t0, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b1⟩, e1, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b2⟩, e2, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b3⟩, e3, hstep⟩ := bind_ok_inv hstep
  obtain ⟨i2, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b4⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨w, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨q, -, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at e1 e2 e3
  obtain ⟨-, rfl⟩ := imu_ok_inv e1
  obtain ⟨-, rfl⟩ := imu_ok_inv e2
  obtain ⟨-, rfl⟩ := imu_ok_inv e3
  injection hstep with hstep; subst hstep
  unfold SameLen
  simp only [alloc.vec.Vec.set, List.length_set]
  exact hv

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.join_len
#print axioms NonosExtraction.SpaceMember.run_len
#print axioms NonosExtraction.SpaceMember.open_len
