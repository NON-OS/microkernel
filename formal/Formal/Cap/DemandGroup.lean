/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The demand-fault budget per thread group (NKA-2026-052,
src/memory/paging/manager/faults/demand_book.rs). A not-present user fault
is filled only while the faulting thread's group has had fewer than
MAX_DEMAND_PAGES pages filled. The charge is keyed by the group the fault
entry resolves, so which thread of the group faults does not matter.

This models a tracked group, the case the audit's nine threads were in: a
slot is kept while any thread of its group is in the process table. The
128-slot table and the shared overflow budget are left out.

- charge_by_group: the outcome depends on the group alone.
- run_fills_le: over any sequence of faults, by any threads of any groups,
  the fills one group gets number at most the budget it had left.
- group_fills_bounded: from zero, that is MAX_DEMAND_PAGES (4096 pages,
  16 MiB), however many threads the group starts. Before the change, the
  audit reached 36,096 with nine threads.
- spent_stays_spent: once a group is spent, every further fill by any of
  its threads is refused.
-/

namespace Formal.Cap.DemandGroup

abbrev Group := Nat
abbrev Thread := Nat

def MAX_DEMAND_PAGES : Nat := 4096

/-- Pages filled per group. -/
abbrev Book := Group → Nat

/-- The book after one more page for `g`. -/
def bump (b : Book) (g : Group) : Book := fun x => if x = g then b g + 1 else b x

/-- One charge to `g`: `some book'` when the fill is taken. The kernel,
    group 0, is never charged. -/
def charge (b : Book) (g : Group) : Option Book :=
  if g = 0 then some b
  else if b g < MAX_DEMAND_PAGES then some (bump b g)
  else none

/-- A fault: the thread that took it, and the group the entry resolved. -/
structure Fault where
  thread : Thread
  group : Group

/-- How many fills `g` gets over a sequence of faults. -/
def fills (g : Group) : Book → List Fault → Nat
  | _, [] => 0
  | b, f :: fs =>
    match charge b f.group with
    | some b' => (if f.group = g then 1 else 0) + fills g b' fs
    | none => fills g b fs

theorem charge_by_group (b : Book) (f₁ f₂ : Fault) (h : f₁.group = f₂.group) :
    charge b f₁.group = charge b f₂.group := by rw [h]

theorem run_fills_le (g : Group) (hg : g ≠ 0) (fs : List Fault) :
    ∀ (b : Book), b g ≤ MAX_DEMAND_PAGES → fills g b fs ≤ MAX_DEMAND_PAGES - b g := by
  induction fs with
  | nil => intro b _; simp [fills]
  | cons f fs ih =>
    intro b hb
    have ihb := ih b hb
    simp only [fills, charge]
    by_cases h0 : f.group = 0
    · rw [if_pos h0]
      have hne : ¬ f.group = g := fun h => hg (h ▸ h0)
      show (if f.group = g then 1 else 0) + fills g b fs ≤ MAX_DEMAND_PAGES - b g
      rw [if_neg hne]; omega
    · rw [if_neg h0]
      by_cases hlt : b f.group < MAX_DEMAND_PAGES
      · rw [if_pos hlt]
        show (if f.group = g then 1 else 0) + fills g (bump b f.group) fs ≤ _
        by_cases hgf : f.group = g
        · have hb' : bump b f.group g = b g + 1 := by simp [bump, hgf]
          rw [hgf] at hlt
          have := ih (bump b f.group) (by rw [hb']; omega)
          rw [hb'] at this
          rw [if_pos hgf]
          omega
        · have hb' : bump b f.group g = b g := by
            simp only [bump]; rw [if_neg (fun h => hgf h.symm)]
          have := ih (bump b f.group) (by rw [hb']; exact hb)
          rw [hb'] at this
          rw [if_neg hgf]
          omega
      · rw [if_neg hlt]
        exact ihb

/-- From an empty book, a group gets at most MAX_DEMAND_PAGES fills, whatever
    the faults and however many of its threads take them. -/
theorem group_fills_bounded (g : Group) (hg : g ≠ 0) (fs : List Fault) :
    fills g (fun _ => 0) fs ≤ MAX_DEMAND_PAGES := by
  have := run_fills_le g hg fs (fun _ => 0) (by simp [MAX_DEMAND_PAGES])
  omega

theorem spent_stays_spent (b : Book) (f : Fault) (hg : f.group ≠ 0)
    (hs : MAX_DEMAND_PAGES ≤ b f.group) : charge b f.group = none := by
  have : ¬ b f.group < MAX_DEMAND_PAGES := by omega
  simp [charge, hg, this]

end Formal.Cap.DemandGroup
