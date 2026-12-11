/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A thread a member list holds is still in the process table.** The premise
`hproc` of `allocated_join_refines` (`PidTakenRefinement.lean`), as a fact of
the order in which the kernel touches the two tables. A pid enters a member
list only after the process table holds it: `create_process` runs
`PROCESS_TABLE.add` before `held::open_process`
(src/process/core/table/create.rs), and a thread spawn runs it before
`held::join_thread` (thread_spawn.rs). It leaves the process table only in
`finalize`, through `terminate_process`, after `release_names` has run
`held::leave_process` for it (src/process/exit/finalize.rs, the only caller
of `terminate_process`). `Ev` is those four events and `step` applies one
under those orders; `listed_in_table` proves every state reached from the
empty one keeps `Listed p → inTable p`. The process table and the exit path
take locks and are not extracted: `step` is the order as written there.
-/
namespace NonosExtraction.ProcListed

/-- What the two tables say of each pid. -/
structure S where
  inTable : Nat → Bool
  listed : Nat → Bool

/-- The kernel events that touch either table for a pid. -/
inductive Ev
  | add (p : Nat)
  | join (p : Nat)
  | leave (p : Nat)
  | remove (p : Nat)

/-- One event, under the kernel order: a join only of a pid the process table
    holds, a removal only of a pid that has left its member list. An event out
    of that order does not happen, and the state stays. -/
def step (s : S) : Ev → S
  | .add p => { s with inTable := fun q => if q = p then true else s.inTable q }
  | .join p => if s.inTable p then
      { s with listed := fun q => if q = p then true else s.listed q } else s
  | .leave p => { s with listed := fun q => if q = p then false else s.listed q }
  | .remove p => if s.listed p then s else
      { s with inTable := fun q => if q = p then false else s.inTable q }

/-- The invariant `hproc` needs. -/
def Good (s : S) : Prop := ∀ p, s.listed p = true → s.inTable p = true

theorem step_good (s : S) (e : Ev) (h : Good s) : Good (step s e) := by
  intro q hq
  cases e with
  | add p =>
    by_cases hqp : q = p
    · simp [step, hqp]
    · simp only [step, hqp, if_false] at hq ⊢; exact h q hq
  | join p =>
    by_cases ht : s.inTable p = true
    · by_cases hqp : q = p
      · subst hqp; simp [step, ht]
      · simp only [step, ht, if_true, hqp, if_false] at hq ⊢; exact h q hq
    · have hs : step s (.join p) = s := by simp [step, ht]
      rw [hs] at hq ⊢; exact h q hq
  | leave p =>
    by_cases hqp : q = p
    · simp [step, hqp] at hq
    · simp only [step, hqp, if_false] at hq ⊢; exact h q hq
  | remove p =>
    by_cases hl : s.listed p = true
    · have hs : step s (.remove p) = s := by simp [step, hl]
      rw [hs] at hq ⊢; exact h q hq
    · have hs : step s (.remove p) =
          { s with inTable := fun r => if r = p then false else s.inTable r } := by
        simp [step, hl]
      rw [hs] at hq ⊢
      by_cases hqp : q = p
      · subst hqp; exact absurd hq hl
      · simp only [hqp, if_false]; exact h q hq

/-- Every state reached from the empty tables by kernel events keeps it. -/
theorem listed_in_table (es : List Ev) :
    Good (es.foldl step ⟨fun _ => false, fun _ => false⟩) := by
  suffices ∀ s, Good s → Good (es.foldl step s) from this _ (by intro p h; simp at h)
  induction es with
  | nil => intro s h; exact h
  | cons e es ih => intro s h; exact ih _ (step_good s e h)

end NonosExtraction.ProcListed

#print axioms NonosExtraction.ProcListed.step_good
#print axioms NonosExtraction.ProcListed.listed_in_table
