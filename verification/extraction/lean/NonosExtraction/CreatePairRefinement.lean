/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.


**Object creation in two paired runs (F-7).** `create_as` names the label
of a create that answers `Ok` (`.create c o kind r h`, taken by the creating
process `c`). `Made`: its premises and the call. `create_paired_left` and
`create_paired_right`: a create by a process outside `D` extends one of two
paired runs; `create_paired_both`: the same create by a member of `D`, in
two kernel states, extends both.
-/

import NonosExtraction.CapCoreCreateAsRefinement
import NonosExtraction.CapCoreLifeRunRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- A create that answers `Ok`, with the premises of `create_as`. -/
structure Made (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (t : Tables) (clock : Std.U64) (c dst : Std.U32) (o : Std.U64) (kind cls : Std.U8)
    (rights : Std.U16) (t' : Tables) (clock' : Std.U64) : Prop where
  slots : P.slots = 4096
  row : ∀ T ∈ t.val, T.slots.length ≤ 4096
  fresh : base.created o.val = none
  kd_ok : kd kind ≠ .process
  cls_ok : P.classOf o.val (kd kind) = cls.val
  acts : Formal.Cap.Acts (abs kd base t clock) c.val
  room : Formal.Cap.Quota (kd kind) → ∀ m, (abs kd base t clock).maskOf c.val = some m →
    base.made c.val < P.limitOf m
  call : capabilities.core.create.create t clock c dst o kind cls rights = ok (.Ok (), t', clock')

section
variable {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} {c dst : Std.U32} {o : Std.U64}
  {kind cls : Std.U8} {rights : Std.U16}

theorem create_does {base : Formal.Cap.St} {t t' : Tables} {clock clock' : Std.U64}
    (M : Made P kd base t clock c dst o kind cls rights t' clock') :
    Formal.Cap.StepAs P (abs kd base t clock)
      (abs kd (createBase base c.val o.val (kd kind) rights.val) t' clock')
      (.create c.val o.val (kd kind) rights.val dst.val) :=
  (spec_of (create_as P kd base t clock c dst o kind cls rights M.slots M.row M.fresh M.kd_ok
    M.cls_ok M.acts M.room) M.call).1 rfl

variable (D : Formal.Cap.Pid → Prop)

/-- **A create by a process outside `D` extends the first of two paired runs.** -/
theorem create_paired_left {base s0 t0 t1 : Formal.Cap.St} {t t' : Tables} {clock clock' : Std.U64}
    (r : Formal.Cap.Paired P D s0 t0 (abs kd base t clock) t1)
    (M : Made P kd base t clock c dst o kind cls rights t' clock') (hout : ¬ D c.val)
    (N : ∀ q, D q → Formal.Cap.Fresh (abs kd base t clock) q →
      Formal.Cap.Fresh (abs kd (createBase base c.val o.val (kd kind) rights.val) t' clock') q) :
    Formal.Cap.Paired P D s0 t0 (abs kd (createBase base c.val o.val (kd kind) rights.val) t' clock')
      t1 :=
  Formal.Cap.Paired.left_as r (create_does M) hout N

/-- **A create by a process outside `D` extends the second of two paired runs.** -/
theorem create_paired_right {base s0 t0 s1 : Formal.Cap.St} {t t' : Tables} {clock clock' : Std.U64}
    (r : Formal.Cap.Paired P D s0 t0 s1 (abs kd base t clock))
    (M : Made P kd base t clock c dst o kind cls rights t' clock') (hout : ¬ D c.val)
    (N : ∀ q, D q → Formal.Cap.Fresh (abs kd base t clock) q →
      Formal.Cap.Fresh (abs kd (createBase base c.val o.val (kd kind) rights.val) t' clock') q) :
    Formal.Cap.Paired P D s0 t0 s1
      (abs kd (createBase base c.val o.val (kd kind) rights.val) t' clock') :=
  Formal.Cap.Paired.right_as r (create_does M) hout N

/-- **The same create by a member of `D` extends two paired runs.** -/
theorem create_paired_both {b1 b2 s0 t0 : Formal.Cap.St} {t1 t1' t2 t2' : Tables}
    {k1 k1' k2 k2' : Std.U64}
    (r : Formal.Cap.Paired P D s0 t0 (abs kd b1 t1 k1) (abs kd b2 t2 k2))
    (M1 : Made P kd b1 t1 k1 c dst o kind cls rights t1' k1')
    (M2 : Made P kd b2 t2 k2 c dst o kind cls rights t2' k2') (hD : D c.val) :
    Formal.Cap.Paired P D s0 t0 (abs kd (createBase b1 c.val o.val (kd kind) rights.val) t1' k1')
      (abs kd (createBase b2 c.val o.val (kd kind) rights.val) t2' k2') :=
  Formal.Cap.Paired.both_as r (create_does M1) (create_does M2) hD
end

#print axioms create_paired_left
#print axioms create_paired_right
#print axioms create_paired_both

end NonosExtraction.CapCoreView
