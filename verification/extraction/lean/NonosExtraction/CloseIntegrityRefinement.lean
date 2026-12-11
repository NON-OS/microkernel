/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A close changes a slot only on authority over its object.**
`close_slot_integrity`: for `life::close` (src/capabilities/core/life.rs),
as Aeneas extracted it, every slot it changes that named an object held a
capability to that object in the table of the closing process, or was a
child of one: by `close_from` the slot is in that table or its parent
was, and under `Formal.Cap.Inv` a parent names the object of its child
(`link`). So the process acting, `pid`, holds a capability to it. The
premises are those of `close_from`.
-/
import NonosExtraction.CloseFromRefinement
import Formal.Cap.Integrity
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.CapCoreView

theorem close_slot_integrity (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base b' : Formal.Cap.St) (h h' : Held) (pid : Std.U32) (key : Std.Usize)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) pid.val)
    (hstep : capabilities.core.life.close h pid key = ok h')
    (I : Formal.Cap.Inv P (absI kd base h.tables h.ipc h.clock)) {o : Formal.Cap.ObjRef}
    (hc : Formal.Cap.SlotChanged (absI kd base h.tables h.ipc h.clock)
      (absI kd b' h'.tables h'.ipc h'.clock) o) :
    ∃ c, Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) c ∧
      Formal.Cap.Holds (absI kd base h.tables h.ipc h.clock) c o := by
  obtain ⟨hf, hb⟩ := close_from P kd base h h' pid key G h64 hclk hacts hstep
  refine ⟨pid.val, hacts, ?_⟩
  obtain ⟨x, hne, hk⟩ := hc
  unfold absI at hne hk ⊢
  rw [lookup_abs, lookup_abs] at hne
  unfold cellN at hne
  split at hne
  · rename_i hp
    split at hne
    · rename_i hh
      set y := refOf x.pid x.handle hp hh with hy
      have hxy : x = absSlot y := by rw [hy, absSlot_refOf]
      have hcy : cell h'.tables y ≠ cell h.tables y := fun e => hne (by rw [e])
      -- the capability at `x` before, naming `o`
      obtain ⟨k0, hk0, ho⟩ : ∃ k0, cell h.tables y = some k0 ∧ k0.object.val = o := by
        rw [hxy, lookup_abs, lookup_abs] at hk
        simp only [absSlot, cellN_absSlot] at hk
        rcases hk with ⟨k, hk, ho⟩ | ⟨k, hk, ho⟩
        · obtain ⟨k0, hk0, rfl⟩ := Option.map_eq_some_iff.mp hk; exact ⟨k0, hk0, ho⟩
        · obtain ⟨k1, hk1, rfl⟩ := Option.map_eq_some_iff.mp hk
          obtain ⟨k0, hk0, e⟩ := hb y k1 hk1
          exact ⟨k0, hk0, by rw [← ho]; show k0.object.val = k1.object.val; rw [e]⟩
      have hl0 : (abs kd { base with ipc := ipcAbs base.ipc h.ipc h.tables.length } h.tables
          h.clock).lookup (absSlot y) = some (absCap kd k0) := by
        rw [lookup_abs]; simp only [absSlot, cellN_absSlot, hk0, Option.map_some]
      rcases hf y hcy with hpid | ⟨k0', fr, hk0', hpar, hfr⟩
      · exact ⟨y.handle.val, absCap kd k0, by rw [← hpid]; exact hl0, ho⟩
      · rw [hk0] at hk0'; injection hk0' with e; subst e
        obtain ⟨k', hk', ho', -⟩ := I.link (absSlot y) (absCap kd k0) (absSlot fr) hl0
          (by show k0.parent.map absSlot = _; rw [hpar]; rfl)
        exact ⟨fr.handle.val, k', by rw [← hfr]; exact hk', by rw [ho']; exact ho⟩
    · exact absurd rfl hne
  · exact absurd rfl hne

end NonosExtraction.CapCoreView

#print axioms NonosExtraction.CapCoreView.close_slot_integrity
