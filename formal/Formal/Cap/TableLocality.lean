/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`table_locality` and `isolated_tables`, from `table_by` of
`Formal.Cap.TableBy`, which names the actor.
-/

import Formal.Cap.TableBy

namespace Formal.Cap

open St

/-- **Locality of capability tables.** A step changes a slot of `q` only when
    a process acting in it is `q` or shares an object with `q`. -/
theorem table_locality {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s)
    (st : Step P s s') {q : Pid} (hc : TableChanged s s' q) :
    ∃ c, Acts s c ∧ (c = q ∨ Shares s c q) := by
  obtain ⟨a, hb⟩ := by_exists st
  exact ⟨a, table_by I J hb hc⟩

/-- **Isolated tables.** If no process acting outside `D` shares an object
    with a member of `D`, a step by an outsider leaves every table of `D`. -/
theorem isolated_tables {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s)
    (st : Step P s s') (D : Pid → Prop)
    (hout : ∀ c, Acts s c → ¬ D c) (hiso : ∀ c q, Acts s c → D q → ¬ Shares s c q)
    {q : Pid} (hq : D q) (h : Handle) : s'.lookup ⟨q, h⟩ = s.lookup ⟨q, h⟩ := by
  apply Classical.byContradiction; intro hne
  obtain ⟨c, hrun, hcq⟩ := table_locality I J st ⟨h, fun e => hne e.symm⟩
  rcases hcq with e | sh
  · subst e; exact hout c hrun hq
  · exact hiso c q hrun hq sh

end Formal.Cap
