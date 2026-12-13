/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Making an object in two paired runs, of the Rust (F-7).** `fresh_create`:
a create step keeps every fresh process fresh, since it writes one slot of
an existing table, the ghost records and the clock. `root_paired_left` and
`root_paired_right`: a `make_steps::root` of a process outside `D` that
answers `Ok` extends one of two paired runs, under the premises of
`root_as`, with no premise on fresh processes.
-/

import NonosExtraction.CapCoreRootRefinement
import NonosExtraction.CapCoreLifeRunRefinement
import Formal.Cap.StepAsLife

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem fresh_create {P : Formal.Cap.Plat} {s s' : Formal.Cap.St} {c q : Formal.Cap.Pid}
    {o : Formal.Cap.ObjRef} {k : Formal.Cap.Kind} {r : Formal.Cap.Rights} {h : Formal.Cap.Handle}
    (d : Formal.Cap.StepAs P s s' (.create c o k r h)) (f : Formal.Cap.Fresh s q) :
    Formal.Cap.Fresh s' q := by
  obtain ⟨st, e⟩ := d
  cases e
  obtain ⟨f1, f2⟩ := f
  refine ⟨f1, ?_⟩
  simp only [Formal.Cap.St.maskOf, Option.map_eq_none_iff] at f2 ⊢
  simp [Formal.Cap.createPost, Formal.Cap.St.tick, Formal.Cap.St.put, f2]

section
variable {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} {D : Formal.Cap.Pid → Prop}
  {base s0 t0 x1 : Formal.Cap.St} {t t' : Tables} {clock clock' : Std.U64} {c dst : Std.U32}
  {o : Std.U64} {kind : Std.U8}

/-- **A root made by a process outside `D` extends the first of two paired runs.** -/
theorem root_paired_left (hslots : P.slots = 4096) (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hkd : KindsNamed kd) (hfresh : base.created o.val = none)
    (hcls : P.classOf o.val (kd kind) = 3) (hacts : Formal.Cap.Acts (abs kd base t clock) c.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m, (abs kd base t clock).maskOf c.val = some m →
      base.made c.val < P.limitOf m)
    (e : capabilities.core.make_steps.root t clock c dst o kind = ok (.Ok (), t', clock'))
    (r : Formal.Cap.Paired P D s0 t0 (abs kd base t clock) x1) (hout : ¬ D c.val) :
    ∃ rights, rightsV kind = some rights ∧ Formal.Cap.Paired P D s0 t0
      (abs kd (createBase base c.val o.val (kd kind) rights.val) t' clock') x1 := by
  obtain ⟨rights, hv, d⟩ := (spec_of (root_as P kd base t clock c dst o kind hslots hrow hkd hfresh
    hcls hacts hroom) e).1 rfl
  exact ⟨rights, hv, Formal.Cap.Paired.left_as r d hout (fun _ _ f => fresh_create d f)⟩

/-- **A root made by a process outside `D` extends the second of two paired runs.** -/
theorem root_paired_right (hslots : P.slots = 4096) (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hkd : KindsNamed kd) (hfresh : base.created o.val = none)
    (hcls : P.classOf o.val (kd kind) = 3) (hacts : Formal.Cap.Acts (abs kd base t clock) c.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m, (abs kd base t clock).maskOf c.val = some m →
      base.made c.val < P.limitOf m)
    (e : capabilities.core.make_steps.root t clock c dst o kind = ok (.Ok (), t', clock'))
    (r : Formal.Cap.Paired P D s0 t0 x1 (abs kd base t clock)) (hout : ¬ D c.val) :
    ∃ rights, rightsV kind = some rights ∧ Formal.Cap.Paired P D s0 t0 x1
      (abs kd (createBase base c.val o.val (kd kind) rights.val) t' clock') := by
  obtain ⟨rights, hv, d⟩ := (spec_of (root_as P kd base t clock c dst o kind hslots hrow hkd hfresh
    hcls hacts hroom) e).1 rfl
  exact ⟨rights, hv, Formal.Cap.Paired.right_as r d hout (fun _ _ f => fresh_create d f)⟩
end

#print axioms fresh_create
#print axioms root_paired_left
#print axioms root_paired_right

end NonosExtraction.CapCoreView
