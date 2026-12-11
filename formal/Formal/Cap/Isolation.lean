/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Isolation of the objects and mappings of a set of processes, the frame half of
noninterference between capsules (F-7) beyond capability tables.

`PrivateTo s D o`: only members of `D` hold a capability to `o`.

- `isolated_objects`: a step taken while every acting process is outside `D`
  changes no notification word, thread level, memory frames or seal of an
  existing object private to `D` (from `obj_integrity`).
- `isolated_maps`: such a step leaves the mappings of an address space private
  to `D` whose every mapping names a memory object private to `D` (from
  `maps_integrity`: an outsider that seals a memory object only removes
  writable mappings of an object it holds, and none is mapped there).
-/

import Formal.Cap.Integrity

namespace Formal.Cap

open St

/-- Only members of `D` hold a capability to `o`. -/
def PrivateTo (s : St) (D : Pid → Prop) (o : ObjRef) : Prop :=
  ∀ p, Holds s p o → D p

/-- **Private objects of an isolated set stay.** -/
theorem isolated_objects {P : Plat} {s s' : St} (st : Step P s s') (D : Pid → Prop)
    (hout : ∀ c, Acts s c → ¬ D c) {o : ObjRef} (hold : s.created o ≠ none)
    (hp : PrivateTo s D o) : ¬ ObjChanged s s' o := by
  intro hc
  obtain ⟨c, ha, hh⟩ := obj_integrity st hold hc
  exact hout c ha (hp c hh)

/-- **Private mappings of an isolated set stay.** -/
theorem isolated_maps {P : Plat} {s s' : St} (st : Step P s s') (D : Pid → Prop)
    (hout : ∀ c, Acts s c → ¬ D c) {o : ObjRef} (hp : PrivateTo s D o)
    (hm : ∀ va e, s.mem.maps o va = some e → PrivateTo s D e.mo) :
    s'.mem.maps o = s.mem.maps o := by
  apply Classical.byContradiction; intro hc
  rcases maps_integrity st (Ne.symm hc) with ⟨c, ha, hh⟩ | ⟨c, mo, ha, hh, H⟩
  · exact hout c ha (hp c hh)
  · apply hc; funext va
    rcases H va with e1 | ⟨_, e, he, hmo, _⟩
    · exact e1
    · subst hmo; exact absurd (hm va e he c hh) (hout c ha)

end Formal.Cap
