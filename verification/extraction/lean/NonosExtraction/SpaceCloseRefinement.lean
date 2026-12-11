/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A close keeps every space listed.** `close_member`: after `life::close`
(src/capabilities/core/life.rs), as Aeneas extracted it, `SpaceListed`
still holds when the member list of the process lists no thread, as for
the close the last `member::leave` makes. Every slot left names a group
other than the process (`close_space`), whose member list the close does
not touch. `hL` is the premise `close_post` takes too.
-/
import NonosExtraction.CloseSpaceRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem close_member (h h' : Held) (pid : Std.U32) (key : Std.Usize)
    (hL : h.ipc.th.val.length ≤ 2 ^ 32) (hm : SpaceListed h)
    (hno : ∀ t, ¬ Listed h pid.val t)
    (hstep : capabilities.core.life.close h pid key = ok h') : SpaceListed h' := by
  rcases close_space h h' pid key hL hstep with rfl | ⟨⟨hp, hmem⟩, hsp⟩
  · exact hm
  intro t x hx hn
  rcases hsp t x hx with h0 | ⟨-, h1⟩
  · exact absurd h0 hn
  obtain ⟨m, hmx, y, hy, hyt⟩ := hm t x h1 hn
  have hxp : x.val ≠ pid.val := fun e => hno t (e ▸ ⟨m, hmx, y, hy, hyt⟩)
  refine ⟨m, ?_, y, hy, hyt⟩
  rw [hmem, List.getElem?_set_ne (Ne.symm hxp)]
  exact hmx

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.close_member
