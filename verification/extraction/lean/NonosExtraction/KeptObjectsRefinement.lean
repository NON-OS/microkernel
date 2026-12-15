/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Only `make` writes the object allocator.** After `life::run`,
`mask::set_mask`, `member::join` and `life::open`
(src/capabilities/core), as Aeneas extracted them, the `objects` of
`Held` are the ones they started with (`run_objects`, `set_mask_objects`,
`join_objects`, `open_objects`). So `ObjInv` and `Created` hold after
them for the same pairs (`KeptCreatedRefinement.lean`).
-/
import NonosExtraction.LenRunRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem run_objects (h h' : Held) (pid : Std.U32) (key : Std.Usize)
    (call : capabilities.core.types.Call)
    (res : core.result.Result Unit capabilities.core.waits.Refused)
    (e : capabilities.core.life.run h pid key call = ok (res, h')) : h'.objects = h.objects := by
  unfold capabilities.core.life.run at e
  obtain ⟨b, -, e⟩ := bind_ok_inv e
  split at e
  · simp only [lift, bind_tc_ok] at e
    obtain ⟨⟨r, s1, i⟩, -, e⟩ := bind_ok_inv e
    cases r with
    | Ok a =>
      obtain ⟨b1, -, e⟩ := bind_ok_inv e
      split at e
      · obtain ⟨⟨_, i1⟩, -, e⟩ := bind_ok_inv e
        cases e; rfl
      · cases e; rfl
    | Err x => cases e; rfl
  · cases e; rfl

theorem set_mask_objects (h h' : Held) (pid : Std.U32) (key : Std.Usize) (m : Std.U64)
    (gone : Std.Usize) (e : capabilities.core.mask.set_mask h pid key m = ok (gone, h')) :
    h'.objects = h.objects := by
  unfold capabilities.core.mask.set_mask at e
  obtain ⟨b, -, e⟩ := bind_ok_inv e
  split at e
  · simp only [lift, bind_tc_ok] at e
    obtain ⟨⟨g, s1, i⟩, -, e⟩ := bind_ok_inv e
    simp at e
    by_cases hg : 0 < g.val
    · rw [if_pos hg] at e
      obtain ⟨_, -, e⟩ := bind_ok_inv e
      obtain ⟨-, rfl⟩ := e; rfl
    · rw [if_neg hg] at e
      obtain ⟨-, rfl⟩ := e; rfl
  · cases e; rfl

theorem join_objects (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (hstep : capabilities.core.member.join h group key tid = ok h') :
    h'.objects = h.objects := by
  rcases join_shape h h' group key tid S hstep with rfl | ⟨-, v2, i2, w1, -, -, -, -, rfl⟩
  · rfl
  · rfl

theorem open_objects (h h' : Held) (pid : Std.U32) (key : Std.Usize) (mask : Std.U64)
    (capacity : Std.Usize) (hstep : capabilities.core.life.open h pid key mask capacity = ok h') :
    h'.objects = h.objects := by
  unfold capabilities.core.life.open at hstep
  simp only [lift, bind_tc_ok] at hstep
  obtain ⟨⟨v, v1, v2⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨t0, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b1⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b2⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b3⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨i2, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b4⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨w, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨q, -, hstep⟩ := bind_ok_inv hstep
  injection hstep with hstep; subst hstep; rfl

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.run_objects
#print axioms NonosExtraction.SpaceMember.set_mask_objects
#print axioms NonosExtraction.SpaceMember.join_objects
#print axioms NonosExtraction.SpaceMember.open_objects
