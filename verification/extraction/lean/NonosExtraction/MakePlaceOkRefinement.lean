/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Placing a picked id returns** (F-6, F-7). `place_ok`: under the
premises of `place_post`, `place` (src/capabilities/core/make.rs), as
Aeneas extracted it, returns for an id `pick` hands out at a pair outside
`S`, from `place_as` and `fresh_of_cr`. `limit_ok`: `quota::limit_for`
returns, over the same crate.
-/
import NonosExtraction.MakePostRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
open NonosExtraction.ObjList (idOf)

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem limit_ok (mask : Std.U64) : ∃ l, capabilities.core.quota.limit_for mask = ok l := by
  unfold capabilities.core.quota.limit_for
  obtain ⟨z, hz, -⟩ := WP.spec_imp_exists
    (U64.ShiftRight_spec mask capabilities.core.quota.REGISTER_SERVICE
      (by simp [capabilities.core.quota.REGISTER_SERVICE]))
  simp only [hz, bind_tc_ok, lift]
  split <;> exact ⟨_, rfl⟩

theorem place_ok (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h : capabilities.core.life.Held) (pid dst : Std.U32) (kind : Std.U8)
    (S : Nat → Nat → Prop) (hslots : P.slots = 4096)
    (hrow : ∀ T ∈ (tabs h).val, T.slots.length ≤ 4096) (hkd : KindsNamed kd)
    (hcls : ∀ o, P.classOf o (kd kind) = 3)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m,
      (absI kd base (tabs h) h.ipc h.clock).maskOf pid.val = some m →
      base.made pid.val < P.limitOf m)
    (hcr : ∀ o, base.created o ≠ none → ∃ g i, o = idOf g i ∧ i < 65536 ∧ S g i)
    (h0 : capabilities.core.life.Held) (S0 : Nat → Nat → Prop) (id : Std.U64) (g i : Nat)
    (ht : tabs h0 = tabs h) (hc : h0.clock = h.clock) (I0 : ObjInv h0.objects S0)
    (hid : id.val = idOf g i) (hlt : i < 65536) (hn : ¬ S g i) :
    ∃ r, capabilities.core.make.place h0 pid dst id kind = ok r := by
  have hA : absI kd base (tabs h) h.ipc h.clock = abs kd (baseOf base h) (tabs h) h.clock := rfl
  obtain ⟨r, hr, -⟩ := WP.spec_imp_exists (place_as P kd (baseOf base h) h0 pid dst id kind S0
    hslots (by rw [ht]; exact hrow) hkd (fresh_of_cr hcr hid hlt hn) (hcls _)
    (by rw [ht, hc, ← hA]; exact hacts) (by rw [ht, hc, ← hA]; exact hroom) I0)
  exact ⟨r, hr⟩

end NonosExtraction.CapCoreView

#print axioms NonosExtraction.CapCoreView.limit_ok
#print axioms NonosExtraction.CapCoreView.place_ok
