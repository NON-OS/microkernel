/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Badges and labelled confinement through `life::run` (M3).** With
`run_refines`, two more of the step theorems of the specification hold of the
extracted `life::run`:
* `run_badge`: a successful call keeps `Formal.Cap.BadgeInv`, so a badged
  capability traces back to a mint from an unbadged one, the badge the
  receiver of a message relies on.
* `run_label_confined`: under a policy over labels closed under transfer,
  a call keeps every holding within the policy, new objects labelled by
  their one holder.
* `run_obj_integrity`: a call changes no notification word, thread level,
  memory object or mapping of an existing object, since it is a table call.
-/

import NonosExtraction.CapCoreLifeRunRefinement
import Formal.Cap.Badge
import Formal.Cap.Label
import Formal.Cap.Integrity

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

section
variable (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize)
    (call : capabilities.core.types.Call) (h' : capabilities.core.life.Held)
    (G : Good P kd (tabs h)) (h64 : System.Platform.numBits = 64)
    (hslots : P.slots = 4096) (hkd : KindsNamed kd)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (S : IpcShape h.ipc) (hL : h.ipc.th.val.length ≤ 2 ^ 32)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running)
    (hblk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
      (tAbs x).slot ≠ none → spaceAbs (tabs h).length q y = y.val)
    (e : capabilities.core.life.run h pid key call = ok (.Ok (), h'))

include G h64 hslots hkd hacts S hL hpast hblk e in
/-- A successful `life::run` is one specification step. -/
theorem run_step :
    Formal.Cap.Step P (absI kd base (tabs h) h.ipc h.clock) (absI kd base (tabs h') h'.ipc h'.clock) :=
  ((run_refines P kd base h pid key call _ h' G h64 hslots hkd hacts S hL hpast hblk e).1 rfl).step

include G h64 hslots hkd hacts S hL hpast hblk e in
/-- **Badges stay traceable through `life::run`.** -/
theorem run_badge (hinv : Formal.Cap.Inv P (absI kd base (tabs h) h.ipc h.clock))
    (B : Formal.Cap.BadgeInv (absI kd base (tabs h) h.ipc h.clock)) :
    Formal.Cap.BadgeInv (absI kd base (tabs h') h'.ipc h'.clock) :=
  Formal.Cap.badge_step hinv B (run_step P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e)

include G h64 hslots hkd hacts S hL hpast hblk e in
/-- **`life::run` keeps holdings within a labelled policy.** -/
theorem run_label_confined {L : Type} (plab : Formal.Cap.Pid → L) (lab : Formal.Cap.ObjRef → L)
    (pas : L → L → Prop) (hcl : ∀ a b e o, pas a e → pas b e → pas a o → pas b o)
    (hrefl : ∀ l, pas l l) (J : Formal.Cap.IpcInv P (absI kd base (tabs h) h.ipc h.clock))
    (hin : ∀ p o, Formal.Cap.Holds (absI kd base (tabs h) h.ipc h.clock) p o → pas (plab p) (lab o))
    (hnew : ∀ p o, (absI kd base (tabs h) h.ipc h.clock).created o = none →
      Formal.Cap.Holds (absI kd base (tabs h') h'.ipc h'.clock) p o → lab o = plab p)
    {p : Formal.Cap.Pid} {o : Formal.Cap.ObjRef}
    (hh : Formal.Cap.Holds (absI kd base (tabs h') h'.ipc h'.clock) p o) : pas (plab p) (lab o) :=
  Formal.Cap.label_confinement plab lab pas hcl hrefl J
    (run_step P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e) hin hnew hh

include G h64 hslots hkd hacts S hL hpast hblk e in
/-- **Objects change only on authority over them.** -/
theorem run_obj_integrity {o : Formal.Cap.ObjRef}
    (hold : (absI kd base (tabs h) h.ipc h.clock).created o ≠ none)
    (hc : Formal.Cap.ObjChanged (absI kd base (tabs h) h.ipc h.clock)
      (absI kd base (tabs h') h'.ipc h'.clock) o) :
    ∃ c, Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) c ∧
      Formal.Cap.Holds (absI kd base (tabs h) h.ipc h.clock) c o :=
  Formal.Cap.obj_integrity
    (run_step P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e) hold hc
end

#print axioms run_badge
#print axioms run_label_confined
#print axioms run_obj_integrity

end NonosExtraction.CapCoreView
