/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Run and the class mask change keep every space listed.** `run_member`
and `set_mask_member`: after `life::run` (src/capabilities/core/life.rs)
and `mask::set_mask` (src/capabilities/core/mask.rs), as Aeneas extracted
them, `SpaceListed` still holds. Neither writes a member list, and the
IPC state they write is that of `cancel_gone`, which keeps every space
slot (`cancel_gone_ok`, under `hL`, the thread count within u32). With
`join_member`, `leave_member` and `open_member`, every writer of `Held`
keeps `SpaceListed`.
-/
import NonosExtraction.LenMaskRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem listed_frame (h h' : Held) (hm : h'.members = h.members)
    (hs : h'.ipc.space = h.ipc.space) (hl : SpaceListed h) : SpaceListed h' := by
  intro t x hx hn
  rw [hs] at hx
  obtain ⟨m, hmx, y, hy, hyt⟩ := hl t x hx hn
  exact ⟨m, by rw [hm]; exact hmx, y, hy, hyt⟩

theorem run_member (h h' : Held) (pid : Std.U32) (key : Std.Usize)
    (call : capabilities.core.types.Call)
    (res : core.result.Result Unit capabilities.core.waits.Refused)
    (hL : h.ipc.th.val.length ≤ 2 ^ 32) (hl : SpaceListed h)
    (e : capabilities.core.life.run h pid key call = ok (res, h')) : SpaceListed h' := by
  unfold capabilities.core.life.run at e
  obtain ⟨b, -, e⟩ := bind_ok_inv e
  split at e
  · simp only [lift, bind_tc_ok] at e
    obtain ⟨⟨r, s1, i⟩, -, e⟩ := bind_ok_inv e
    cases r with
    | Ok a =>
      obtain ⟨b1, -, e⟩ := bind_ok_inv e
      split at e
      · obtain ⟨⟨w, i1⟩, ec, e⟩ := bind_ok_inv e
        obtain ⟨-, rfl⟩ := e
        exact listed_frame h _ rfl (cancel_gone_ok _ h.ipc w i1 hL ec).1 hl
      · simp only [Result.ok.injEq, Prod.mk.injEq] at e; obtain ⟨-, rfl⟩ := e
        exact listed_frame h _ rfl rfl hl
    | Err x =>
      simp only at e; obtain ⟨-, rfl⟩ := e
      exact listed_frame h _ rfl rfl hl
  · simp only [Result.ok.injEq, Prod.mk.injEq] at e; obtain ⟨-, rfl⟩ := e; exact hl

theorem set_mask_member (h h' : Held) (pid : Std.U32) (key : Std.Usize) (m : Std.U64)
    (gone : Std.Usize) (hL : h.ipc.th.val.length ≤ 2 ^ 32) (hl : SpaceListed h)
    (e : capabilities.core.mask.set_mask h pid key m = ok (gone, h')) : SpaceListed h' := by
  unfold capabilities.core.mask.set_mask at e
  obtain ⟨b, -, e⟩ := bind_ok_inv e
  split at e
  · simp only [lift, bind_tc_ok] at e
    obtain ⟨⟨g, s1, i⟩, -, e⟩ := bind_ok_inv e
    simp at e
    by_cases hg : 0 < g.val
    · rw [if_pos hg] at e
      obtain ⟨⟨w, i1⟩, ec, e⟩ := bind_ok_inv e
      obtain ⟨-, rfl⟩ := e
      exact listed_frame h _ rfl (cancel_gone_ok _ h.ipc w i1 hL ec).1 hl
    · rw [if_neg hg] at e
      obtain ⟨-, rfl⟩ := e
      exact listed_frame h _ rfl rfl hl
  · simp only [Result.ok.injEq, Prod.mk.injEq] at e; obtain ⟨-, rfl⟩ := e; exact hl

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.run_member
#print axioms NonosExtraction.SpaceMember.set_mask_member
