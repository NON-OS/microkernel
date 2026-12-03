/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

A fault ends its thread group (src/process/exit/fault_group.rs, branch
proc-fault-ends-group).

A thread that faults ends every other live thread whose tgid is its own, with
status `128 + signo`, pass after pass until a pass finds none, and then
itself. This follows the code as built:

- a pass selects exactly the threads other than the faulting one whose tgid
  is the group's and whose state is live (not Zombie, not Terminated);
- each selected thread is torn down to `Zombie status`;
- a thread is created only by a live thread, into that thread's group.

The theorems: a pass touches no thread outside the group (`pass_frame`), and
leaves no live member but the faulting thread (`pass_ends`); after a pass no
thread can join the group until the faulting thread itself acts
(`no_join_after_pass`), so the second pass finds nothing and the loop ends
(`second_pass_noop`); and the end state has every member of the group ended,
each one this fault ended with `128 + signo`, and nothing outside the group
changed (`fault_ends_group`, `fault_frame`).

Two threads of one group faulting at once: the code lets only the first to
claim the tgid run the passes, so in this model one fault is one atomic
transition, as the claim makes it.
-/

namespace Formal.Cap.FaultGroup

abbrev Pid := Nat

/-- A thread's state, as `live` in the code reads it. -/
inductive St where
  | live
  | zombie (status : Nat)
  | terminated
  deriving DecidableEq, Repr

def St.isLive : St → Bool
  | .live => true
  | _ => false

/-- The process table: the threads present, each one's tgid and state. -/
structure Table where
  pids : List Pid
  tgid : Pid → Nat
  st : Pid → St

/-- Whether a pass of the fault in `p` on group `g` ends `q`: the filter in
    `end_group_on_fault`. -/
def selects (T : Table) (p : Pid) (g : Nat) (q : Pid) : Bool :=
  q != p && T.tgid q == g && (T.st q).isLive

/-- One pass: every selected thread becomes a zombie with `status`. -/
def pass (T : Table) (p : Pid) (g : Nat) (status : Nat) : Table :=
  { T with st := fun q => if q ∈ T.pids ∧ selects T p g q = true then .zombie status else T.st q }

/-- A new thread, created by the live thread `parent` into its own group. -/
def spawn (T : Table) (parent child : Pid) : Option Table :=
  if parent ∈ T.pids ∧ (T.st parent).isLive = true ∧ child ∉ T.pids then
    some { pids := child :: T.pids,
           tgid := fun q => if q = child then T.tgid parent else T.tgid q,
           st := fun q => if q = child then .live else T.st q }
  else none

/-- The whole fault: two passes (the second finds nothing, `second_pass_noop`),
    then the faulting thread itself. -/
def fault (T : Table) (p : Pid) (signo : Nat) : Table :=
  let g := T.tgid p
  let s := 128 + signo
  let T2 := pass (pass T p g s) p g s
  { T2 with st := fun q => if q = p then .zombie s else T2.st q }

/-- A pass changes no thread outside the group, nor the faulting thread. -/
theorem pass_frame (T : Table) (p : Pid) (g s : Nat) (q : Pid)
    (h : T.tgid q ≠ g ∨ q = p) : (pass T p g s).st q = T.st q := by
  simp only [pass, selects]
  rcases h with h | h
  · simp [h]
  · subst h; simp

/-- After a pass, no thread of the group but the faulting one is live. -/
theorem pass_ends (T : Table) (p : Pid) (g s : Nat) (q : Pid)
    (hq : q ∈ T.pids) (hg : T.tgid q = g) (hp : q ≠ p) :
    ((pass T p g s).st q).isLive = false := by
  show (if q ∈ T.pids ∧ selects T p g q = true then St.zombie s else T.st q).isLive = false
  by_cases hl : (T.st q).isLive = true
  · rw [if_pos ⟨hq, by simp [selects, hg, hp, hl]⟩]; rfl
  · rw [if_neg (fun h => hl (by have h2 := h.2; simp [selects] at h2; exact h2.2))]
    simpa using hl

/-- Each thread a pass ends gets exactly the fault's status. -/
theorem pass_status (T : Table) (p : Pid) (g s : Nat) (q : Pid)
    (h : q ∈ T.pids ∧ selects T p g q = true) : (pass T p g s).st q = .zombie s := by
  simp [pass, h]

/-- After a pass, only the faulting thread can create a thread in the
    group: any other would-be parent there is no longer live. -/
theorem no_join_after_pass (T : Table) (p : Pid) (g s : Nat) (parent child : Pid)
    (hpar : parent ∈ T.pids) (hg : T.tgid parent = g) (hne : parent ≠ p) :
    spawn (pass T p g s) parent child = none := by
  have := pass_ends T p g s parent hpar hg hne
  simp [spawn, this]

/-- So, with no thread created in between, a second pass changes nothing:
    the loop in the code ends after it. -/
theorem second_pass_noop (T : Table) (p : Pid) (g s : Nat) :
    (pass (pass T p g s) p g s).st = (pass T p g s).st := by
  funext q
  show (if q ∈ T.pids ∧ selects (pass T p g s) p g q = true then St.zombie s else (pass T p g s).st q) = _
  by_cases hm : q ∈ T.pids
  · by_cases hsel : selects (pass T p g s) p g q = true
    · simp only [selects, Bool.and_eq_true, bne_iff_ne, ne_eq, beq_iff_eq] at hsel
      obtain ⟨⟨hp, hg⟩, hl⟩ := hsel
      have := pass_ends T p g s q hm hg hp
      rw [this] at hl; exact absurd hl (by decide)
    · simp [hsel]
  · simp [hm]

/-- No thread outside the faulting thread's group changes state. -/
theorem fault_frame (T : Table) (p : Pid) (signo : Nat) (q : Pid)
    (h : T.tgid q ≠ T.tgid p) : (fault T p signo).st q = T.st q := by
  have hqp : q ≠ p := fun e => h (e ▸ rfl)
  simp only [fault, hqp, if_false]
  rw [pass_frame (pass T p (T.tgid p) (128 + signo)) p (T.tgid p) (128 + signo) q (Or.inl h),
    pass_frame T p (T.tgid p) (128 + signo) q (Or.inl h)]

/-- Every thread of the group is ended by the fault: each one that was live
    is a zombie with `128 + signo`, and each one that was not keeps the end
    it already had. The faulting thread ends last, with the same status. -/
theorem fault_ends_group (T : Table) (p : Pid) (signo : Nat) (q : Pid)
    (hq : q ∈ T.pids) (hg : T.tgid q = T.tgid p) :
    (fault T p signo).st q = .zombie (128 + signo) ∨
      ((fault T p signo).st q = T.st q ∧ (T.st q).isLive = false) := by
  by_cases hqp : q = p
  · subst hqp; left; simp [fault]
  · simp only [fault, hqp, if_false]
    rw [second_pass_noop]
    by_cases hl : (T.st q).isLive = true
    · left
      apply pass_status
      simp [selects, hq, hg, hqp, hl]
    · right
      have hns : ¬ (q ∈ T.pids ∧ selects T p (T.tgid p) q = true) := by
        simp [selects, hl]
      simp only [pass, hns, if_false]
      exact ⟨by first | rfl | trivial, by simpa using hl⟩

/-- In particular no thread of the group is left live. -/
theorem fault_leaves_none_live (T : Table) (p : Pid) (signo : Nat) (q : Pid)
    (hq : q ∈ T.pids) (hg : T.tgid q = T.tgid p) :
    ((fault T p signo).st q).isLive = false := by
  rcases fault_ends_group T p signo q hq hg with h | ⟨h, hl⟩
  · rw [h]; rfl
  · rw [h]; exact hl

end Formal.Cap.FaultGroup
