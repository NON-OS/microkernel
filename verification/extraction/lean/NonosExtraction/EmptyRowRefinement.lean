/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**A table with no capability left may be emptied (F-6).** `close` ends by
writing `Table::EMPTY`, which is not live, over the table of the closed
process, whose slots its Delete loop emptied. `kill_good`: when no slot of
the table at `i` holds a capability, the tables with that row replaced by
`Table::EMPTY` are `Good` if the tables were. No slot changes
(`cell_kill`), so no parent and no derivation; the index entries of the row
read as empty, and no list of the index passes through it, since every
entry of a list holds a capability (`ParHeld`).
-/

import NonosExtraction.CapCoreReachRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

section
variable {t u : Tables} {i : Nat} (hu : u.val = t.val.set i capabilities.core.types.Table.EMPTY)

include hu in
theorem kill_get (p : Nat) : u.val[p]? =
    if p = i then (t.val[p]?).map (fun _ => capabilities.core.types.Table.EMPTY) else t.val[p]? := by
  rw [hu, List.getElem?_set]
  by_cases hp : p = i
  · subst hp; simp only [if_true]
    split <;> rename_i hl
    · rw [List.getElem?_eq_getElem hl]; rfl
    · rw [List.getElem?_eq_none (by omega)]; rfl
  · rw [if_neg (Ne.symm hp), if_neg hp]

include hu in
theorem kill_off (y : SlotRef) (hy : y.pid.val ≠ i) : cell u y = cell t y ∧ lnk u y = lnk t y ∧
    addrB u y = addrB t y ∧ ∀ h, okB u y.pid h = okB t y.pid h := by
  have e := kill_get hu y.pid.val
  rw [if_neg hy] at e
  refine ⟨?_, ?_, ?_, fun h => ?_⟩
  · unfold cell; rw [e]
  · unfold lnk; rw [e]
  · unfold addrB; rw [e]
  · unfold okB; rw [e]

include hu in
theorem kill_on (y : SlotRef) (hy : y.pid.val = i) : cell u y = none ∧
    lnk u y = capabilities.core.links.Link.NONE ∧ addrB u y = false ∧ ∀ h, okB u y.pid h = false := by
  have e := kill_get hu y.pid.val
  rw [if_pos hy] at e
  refine ⟨?_, ?_, ?_, fun h => ?_⟩
  · unfold cell; rw [e]; cases t.val[y.pid.val]? <;> simp [capabilities.core.types.Table.EMPTY]
  · unfold lnk; rw [e]; cases t.val[y.pid.val]? <;> simp [capabilities.core.types.Table.EMPTY]
  · unfold addrB; rw [e]; cases t.val[y.pid.val]? <;> simp [capabilities.core.types.Table.EMPTY]
  · unfold okB; rw [e]; cases t.val[y.pid.val]? <;> simp [capabilities.core.types.Table.EMPTY]

variable (hcell : ∀ y : SlotRef, y.pid.val = i → cell t y = none)

include hu hcell in
theorem cell_kill (y : SlotRef) : cell u y = cell t y := by
  by_cases hy : y.pid.val = i
  · rw [(kill_on hu y hy).1, hcell y hy]
  · exact (kill_off hu y hy).1

include hu hcell in
theorem parV_kill (y : SlotRef) : parV u y = parV t y := by
  unfold parV; rw [cell_kill hu hcell]

theorem desc_of {a b : SlotRef} (hp : ∀ y, parV u y = parV t y) (h : DescV u a b) : DescV t a b := by
  induction h with
  | child h => exact DescV.child (by rw [← hp]; exact h)
  | up _ h ih => exact DescV.up ih (by rw [← hp]; exact h)

include hu hcell in
/-- **Emptying a table that holds no capability keeps the tables `Good`.** -/
theorem kill_good {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} (G : Good P kd t) :
    Good P kd u := by
  have pk := parV_kill hu hcell
  refine ⟨⟨⟨fun p => ?_, fun y hy => ?_, fun y hy => ?_, fun y h => ?_⟩, fun y z h => ?_,
    fun y hok => ?_⟩, fun T hT => ?_, ?_, fun y k hk => ?_⟩
  · by_cases hp : p.pid.val = i
    · refine ⟨[], ?_, List.nodup_nil, fun y => ?_⟩
      · rw [(kill_on hu p hp).2.1]; simp only [capabilities.core.links.Link.NONE]
        exact Sibs.nil none
      · simp only [List.not_mem_nil, false_iff]; intro h; rw [pk] at h
        exact G.inv.held y p h (hcell p hp)
    · obtain ⟨l, hs, hn, hm⟩ := G.inv.idx.inv p
      refine ⟨l, ?_, hn, fun y => by rw [pk]; exact hm y⟩
      rw [(kill_off hu p hp).2.1]
      refine sibs_frame hs fun c hc => ?_
      have hc' := (hm c).1 hc
      have hne : c.pid.val ≠ i := by
        intro e; unfold parV at hc'; rw [hcell c e] at hc'; cases hc'
      rw [(kill_off hu c hne).2.1]; exact ⟨rfl, rfl⟩
  · rw [cell_kill hu hcell] at hy
    have hne : y.pid.val ≠ i := fun e => hy (hcell y e)
    rw [(kill_off hu y hne).2.2.1]; exact G.inv.idx.addr y hy
  · by_cases hy' : y.pid.val = i
    · rw [(kill_on hu y hy').2.1]; simp [capabilities.core.links.Link.NONE]
    · rw [(kill_off hu y hy').2.1]; rw [pk] at hy; exact G.inv.idx.free y hy
  · exact G.inv.idx.acyc y (desc_of pk h)
  · rw [pk] at h; rw [cell_kill hu hcell]; exact G.inv.held y z h
  · by_cases hy : y.pid.val = i
    · rw [(kill_on hu y hy).2.2.2] at hok; cases hok
    · rw [(kill_off hu y hy).2.2.2] at hok; rw [(kill_off hu y hy).2.2.1]; exact G.inv.cover y hok
  · rw [hu] at hT
    rcases List.mem_or_eq_of_mem_set hT with h | rfl
    · exact G.rows T h
    · simp [capabilities.core.types.Table.EMPTY]
  · show u.val.length ≤ 2 ^ 32; rw [hu, List.length_set]; exact G.tables
  · rw [cell_kill hu hcell] at hk; exact G.classes y k hk
end

#print axioms kill_good

end NonosExtraction.CapCoreView
