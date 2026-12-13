/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`close` refines `exit`.** `close_post` (`CapCoreCloseRefinesRefinement.lean`)
takes a close by the owner to a `DelChain` of `.delete pid` and a state whose
`exitPost` is what the kernel leaves; `exit` conditions hold there:
`pid` acts on its table, which is now empty, and no other thread acts on it.
The premises are `close_post`, named there.
-/

import NonosExtraction.CapCoreCloseRefinesRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- **`close` refines `exit`**: a close by the owner deletes every
    capability of table `pid` through `.delete pid` steps (`DelChain`) and
    then takes the process out through the step `.exit pid`, whose post-state is what the kernel
    leaves, read with `closeBase`; a close by anyone else changes nothing. -/
theorem close_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (pid : Std.U32) (key : Std.Usize) (S : IpcShape h.ipc)
    (hL : h.ipc.th.val.length ≤ 2 ^ 32) (hp : pid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (hblk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
      (tAbs x).slot ≠ none → spaceAbs h.tables.length q y = y.val)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) pid.val)
    (hown : ∀ u, (absI kd base h.tables h.ipc h.clock).ipc.space u = pid.val → u = pid.val)
    (hin : (absI kd base h.tables h.ipc h.clock).ipc.inbox pid.val = none)
    (hstep : capabilities.core.life.close h pid key = ok h') :
    h' = h ∨ ∃ s, DelChain P pid.val (absI kd base h.tables h.ipc h.clock) s ∧
      Formal.Cap.StepAs P s (absI kd (closeBase base pid.val) h'.tables h'.ipc h'.clock)
        (.exit pid.val) := by
  rcases close_post P kd base h h' pid key S hL hp hn hpast hblk G h64 hclk J hacts hown hin hstep with
    e | ⟨s, hsteps, hacts', hnone, hipc, hsb, heq⟩
  · exact Or.inl e
  right
  refine ⟨s, hsteps, ?_⟩
  rw [heq]
  obtain ⟨u0, u, hu, hsu⟩ := hacts
  have hup := hown u hsu
  subst hup
  have hsb' := hsb; unfold SameBut at hsb'
  refine Formal.Cap.StepAs.exit s pid.val hacts'.1 hnone ⟨?_, fun w hw => hown w ?_⟩
  · rw [hipc]; unfold Formal.Cap.cancelGone; simp only [hu]; rfl
  · rw [hipc] at hw; exact hw

#print axioms close_refines

end NonosExtraction.CapCoreView
