/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`core::make` returns a step of the specification** (F-6, F-7).
`make_total`: under the premises of `make_refines` and `SameLen`, `make`
(src/capabilities/core/make.rs), as Aeneas extracted it, returns
(`make_ok`), and what it returns meets `MakePost` (`make_refines`): an
`Ok id` is one `.create` step of a fresh id, a refusal keeps the tables
and the clock, and the allocator invariant holds after it.
-/
import NonosExtraction.MakeOkRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step
open NonosExtraction.ObjList (idOf)
open NonosExtraction.SpaceMember (SameLen)

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem make_total (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize)
    (kind : Std.U8) (dst : Std.U32) (S : Nat → Nat → Prop) (hslots : P.slots = 4096)
    (hrow : ∀ T ∈ (tabs h).val, T.slots.length ≤ 4096) (hkd : KindsNamed kd)
    (hcls : ∀ o, P.classOf o (kd kind) = 3)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m,
      (absI kd base (tabs h) h.ipc h.clock).maskOf pid.val = some m →
      base.made pid.val < P.limitOf m)
    (I : ObjInv h.objects S)
    (hcr : ∀ o, base.created o ≠ none → ∃ g i, o = idOf g i ∧ i < 65536 ∧ S g i)
    (hp : pid.val + 1 ≤ Usize.max) (hl : SameLen h) :
    ∃ res h', capabilities.core.make.make h pid key kind dst = ok (res, h') ∧
      MakePost P kd base h pid kind dst S res h' := by
  obtain ⟨⟨res, h'⟩, e⟩ :=
    make_ok P kd base h pid key kind dst S hslots hrow hkd hcls hacts hroom I hcr hp hl
  exact ⟨res, h', e,
    make_refines P kd base h pid key kind dst S res h' hslots hrow hkd hcls hacts hroom I hcr hp e⟩

end NonosExtraction.CapCoreView

#print axioms NonosExtraction.CapCoreView.make_total
