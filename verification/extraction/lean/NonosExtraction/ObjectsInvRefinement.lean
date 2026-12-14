/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Object ids and the allocator invariant (F-6, F-7).** An id is a
generation and an index, `idOf g i = g * 2^16 + i`; `idOf_inj`: distinct
pairs below `2^16` give distinct ids. `ObjInv o S`: the vectors of
`Objects` agree in length, at most `OBJECTS` indices, every generation
below `2^48`, every free index names an unused slot and is listed once,
and every pair `S` records as handed out is at or below the generation of
its index, and not on the free list at that generation. `objInv_list`:
`ObjInv` is `ObjInvL` on the four vectors, the invariant
`ObjectsReleaseRefinement.lean` keeps through `release` and `give_back`.
-/

import NonosExtraction.CapCoreIpcViewRefinement
import NonosExtraction.ObjInvListRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The id of generation `g` at index `i`. -/
def idOf (g i : Nat) : Nat := g * 65536 + i

theorem idOf_inj {g i g' i' : Nat} (hi : i < 65536) (hi' : i' < 65536)
    (e : idOf g i = idOf g' i') : g = g' ∧ i = i' := by
  unfold idOf at e
  omega

/-- The allocator state and the pairs handed out so far. -/
structure ObjInv (o : capabilities.core.objects.Objects) (S : Nat → Nat → Prop) : Prop where
  glen : o.gen.length = o.used.length
  klen : o.kind.length = o.used.length
  room : o.used.length ≤ 65536
  gbound : ∀ (i : Nat) (x : Std.U64), o.gen.val[i]? = some x → x.val < 2 ^ 48
  fr : ∀ j ∈ o.free.val, o.used.val[j.val]? = some false
  nd : o.free.val.Nodup
  iss : ∀ (g i : Nat), S g i → ∃ x : Std.U64, o.gen.val[i]? = some x ∧ g ≤ x.val ∧
    (g = x.val → ∀ j ∈ o.free.val, j.val ≠ i)

theorem obits : capabilities.core.ipc.types.OBJ_INDEX_BITS = 16#u32 := by
  unfold capabilities.core.ipc.types.OBJ_INDEX_BITS; rfl

theorem objInv_list (o : capabilities.core.objects.Objects) (S : Nat → Nat → Prop) :
    ObjInv o S ↔ NonosExtraction.ObjList.ObjInvL o.gen.val o.kind.val o.used.val o.free.val S :=
  ⟨fun I => ⟨I.glen, I.klen, I.room, I.gbound, I.fr, I.nd, I.iss⟩,
   fun I => ⟨I.glen, I.klen, I.room, I.gbound, I.fr, I.nd, I.iss⟩⟩

#print axioms idOf_inj
#print axioms objInv_list

end NonosExtraction.CapCoreView
