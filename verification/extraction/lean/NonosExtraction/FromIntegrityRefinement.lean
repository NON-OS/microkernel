/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A change that comes from one table is made on its authority.**
`from_integrity`: when tables `t'` keep `CellsBack` and `FromPid` of `t`
for table `pid`, every slot that differs between `abs` of them and named
an object held a capability to that object in table `pid` or was a child
of one there; under `Formal.Cap.Inv` a parent names the object of its
child (`link`), so `pid`, acting, holds a capability to it. `close_from`,
`narrow_from` and the last leave give the two facts.
-/
import NonosExtraction.CloseFromRefinement
import Formal.Cap.Integrity
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.CapCoreView

theorem from_integrity (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (b b' : Formal.Cap.St)
    (t t' : Tables) (c c' : Std.U64) (pid : Std.U32) (hf : FromPid t t' pid) (hb : CellsBack t t')
    (hacts : Formal.Cap.Acts (abs kd b t c) pid.val) (I : Formal.Cap.Inv P (abs kd b t c))
    {o : Formal.Cap.ObjRef} (hc : Formal.Cap.SlotChanged (abs kd b t c) (abs kd b' t' c') o) :
    ∃ q, Formal.Cap.Acts (abs kd b t c) q ∧ Formal.Cap.Holds (abs kd b t c) q o := by
  refine ⟨pid.val, hacts, ?_⟩
  obtain ⟨x, hne, hk⟩ := hc
  rw [lookup_abs, lookup_abs] at hne
  unfold cellN at hne
  split at hne
  · rename_i hp
    split at hne
    · rename_i hh
      set y := refOf x.pid x.handle hp hh with hy
      have hxy : x = absSlot y := by rw [hy, absSlot_refOf]
      have hcy : cell t' y ≠ cell t y := fun e => hne (by rw [e])
      -- the capability at `x` before, naming `o`
      obtain ⟨k0, hk0, ho⟩ : ∃ k0, cell t y = some k0 ∧ k0.object.val = o := by
        rw [hxy, lookup_abs, lookup_abs] at hk
        simp only [absSlot, cellN_absSlot] at hk
        rcases hk with ⟨k, hk, ho⟩ | ⟨k, hk, ho⟩
        · obtain ⟨k0, hk0, rfl⟩ := Option.map_eq_some_iff.mp hk; exact ⟨k0, hk0, ho⟩
        · obtain ⟨k1, hk1, rfl⟩ := Option.map_eq_some_iff.mp hk
          obtain ⟨k0, hk0, e⟩ := hb y k1 hk1
          exact ⟨k0, hk0, by rw [← ho]; show k0.object.val = k1.object.val; rw [e]⟩
      have hl0 : (abs kd b t c).lookup (absSlot y) = some (absCap kd k0) := by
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

#print axioms NonosExtraction.CapCoreView.from_integrity
