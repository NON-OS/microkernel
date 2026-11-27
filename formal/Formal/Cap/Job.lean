/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Job control: a stop flag beside the scheduling state (docs/kernel/job-control-stop.md).

The capability model above has no scheduler, so the scheduler's part of each
thread lives in a layer beside it: what state the thread is in, whether it is
stopped, how many times it is on a run queue, its parent, and whether it is a
foreign guest's. A job state pairs that layer with the capability state.

This follows the code as built (branch kernel-job-control): the run queue
holds every ready and running thread, refuses a duplicate, and drops a thread
only when it sleeps or exits; stop and continue change the flag and nothing
else; and both paths that make a thread run, claim and the hand-off run_on,
refuse a flagged thread under its state lock.

Every step of the capability model is a step here and leaves the layer alone;
every scheduler step leaves the capability state alone. Each scheduler step is
one atomic transition, as the code makes it under the thread's state lock.
The interleavings that lock rules out are therefore not steps of this model;
that the code takes them under it is what the Kani harnesses check.
-/

import Formal.Cap.Mem

namespace Formal.Cap.Job

open Formal.Cap

/-- The scheduling state of one thread. Stopped is not one of them. -/
inductive TS where
  | ready
  | running
  | sleeping
  | blocked
  | dead
  deriving DecidableEq, Repr

/-- On the run queue: the queue holds the ready and the running. -/
def TS.live : TS → Bool
  | .ready | .running => true
  | _ => false

structure Sched where
  ts : Pid → TS
  stopped : Pid → Bool
  /-- How many times the thread is on the run queue. -/
  queued : Pid → Nat
  parent : Pid → Option Pid
  /-- The thread group (`thread_group_id`). -/
  group : Pid → Nat
  /-- A foreign guest's thread: its personality alone controls it. -/
  guest : Pid → Bool

structure JSt where
  base : St
  sched : Sched

/-- Who may stop or continue `p` (`authorize`): its parent, for a native
    thread outside the caller's own thread group. -/
def mayJob (sc : Sched) (caller p : Pid) : Prop :=
  sc.parent p = some caller ∧ sc.guest p = false ∧ sc.group p ≠ sc.group caller

/-- Queue a thread unless it is queued already (`insert` refuses a
    duplicate). -/
def enqueue (q : Nat) : Nat := if q = 0 then 1 else q

inductive JStep (P : Plat) : JSt → JSt → Prop
  /-- Any step of the capability model. The scheduler layer is untouched. -/
  | base {s s' : St} {sc : Sched} : Step P s s' → JStep P ⟨s, sc⟩ ⟨s', sc⟩
  /-- `stop`: set the flag. Nothing else changes. -/
  | stop {s : St} {sc : Sched} {caller p : Pid} : mayJob sc caller p →
      JStep P ⟨s, sc⟩ ⟨s, { sc with stopped := setF sc.stopped p true }⟩
  /-- `continue`: clear the flag. Nothing else changes. -/
  | cont {s : St} {sc : Sched} {caller p : Pid} : mayJob sc caller p →
      JStep P ⟨s, sc⟩ ⟨s, { sc with stopped := setF sc.stopped p false }⟩
  /-- A wake: a sleeper or blocked thread becomes ready and is queued, flag
      or no flag. -/
  | wake {s : St} {sc : Sched} {p : Pid} : (sc.ts p = .sleeping ∨ sc.ts p = .blocked) →
      JStep P ⟨s, sc⟩ ⟨s, { sc with
        ts := setF sc.ts p .ready
        queued := setF sc.queued p (enqueue (sc.queued p)) }⟩
  /-- A CPU claims a ready thread; a flagged one it refuses. -/
  | claim {s : St} {sc : Sched} {p : Pid} :
      sc.ts p = .ready → sc.stopped p = false →
      JStep P ⟨s, sc⟩ ⟨s, { sc with ts := setF sc.ts p .running }⟩
  /-- The hand-off: a preempted thread with nothing else to run runs on,
      refused when flagged. -/
  | runOn {s : St} {sc : Sched} {p : Pid} :
      sc.ts p = .ready → sc.stopped p = false →
      JStep P ⟨s, sc⟩ ⟨s, { sc with ts := setF sc.ts p .running }⟩
  /-- A preemption or a yield: the running thread is ready again, still
      queued. -/
  | preempt {s : St} {sc : Sched} {p : Pid} : sc.ts p = .running →
      JStep P ⟨s, sc⟩ ⟨s, { sc with ts := setF sc.ts p .ready }⟩
  /-- The running thread sleeps or blocks, and leaves the queue. -/
  | sleep {s : St} {sc : Sched} {p : Pid} (t : TS) :
      sc.ts p = .running → (t = .sleeping ∨ t = .blocked) →
      JStep P ⟨s, sc⟩ ⟨s, { sc with
        ts := setF sc.ts p t
        queued := setF sc.queued p 0 }⟩
  /-- Teardown, stopped or not: off the queue. -/
  | exit {s : St} {sc : Sched} {p : Pid} :
      JStep P ⟨s, sc⟩ ⟨s, { sc with
        ts := setF sc.ts p .dead
        queued := setF sc.queued p 0 }⟩

/-- The initial scheduler layer: nothing runs, nothing is queued. -/
def Sched.init : Sched where
  ts := fun _ => .dead
  stopped := fun _ => false
  queued := fun _ => 0
  parent := fun _ => none
  group := fun _ => 0
  guest := fun _ => false

inductive JReachable (P : Plat) : JSt → Prop
  | boot : JReachable P ⟨init P, Sched.init⟩
  | step {j j' : JSt} : JReachable P j → JStep P j j' → JReachable P j'

/-- The queue discipline: a thread is queued once exactly when it is ready
    or running, and otherwise not at all. -/
def QInv (sc : Sched) : Prop :=
  ∀ p, sc.queued p = if (sc.ts p).live then 1 else 0

theorem qinv_init : QInv Sched.init := by
  intro p; simp [Sched.init, TS.live]

theorem qinv_step {P : Plat} {j j' : JSt} (hi : QInv j.sched) (hs : JStep P j j') :
    QInv j'.sched := by
  cases hs with
  | base _ => exact hi
  | stop _ => exact hi
  | cont _ => exact hi
  | @wake s sc p hw =>
    intro q
    have hq := hi q
    dsimp only at hq ⊢
    by_cases hqp : q = p
    · subst hqp
      have h0 : sc.queued q = 0 := by
        rw [hq]; rcases hw with h | h <;> simp [h, TS.live]
      simp [setF_apply, enqueue, h0, TS.live]
    · simp only [setF_apply, hqp, if_false]; exact hq
  | @claim s sc p hr _ =>
    intro q
    have hq := hi q
    dsimp only at hq ⊢
    by_cases hqp : q = p
    · subst hqp; simp only [setF_apply, if_true]; rw [hq, hr]; rfl
    · simp only [setF_apply, hqp, if_false]; exact hq
  | @runOn s sc p hr _ =>
    intro q
    have hq := hi q
    dsimp only at hq ⊢
    by_cases hqp : q = p
    · subst hqp; simp only [setF_apply, if_true]; rw [hq, hr]; rfl
    · simp only [setF_apply, hqp, if_false]; exact hq
  | @preempt s sc p hrun =>
    intro q
    have hq := hi q
    dsimp only at hq ⊢
    by_cases hqp : q = p
    · subst hqp; simp only [setF_apply, if_true]; rw [hq, hrun]; rfl
    · simp only [setF_apply, hqp, if_false]; exact hq
  | @sleep s sc p t _ ht =>
    intro q
    have hq := hi q
    dsimp only at hq ⊢
    by_cases hqp : q = p
    · subst hqp; rcases ht with h | h <;> subst h <;> simp [setF_apply, TS.live]
    · simp only [setF_apply, hqp, if_false]; exact hq
  | @exit s sc p =>
    intro q
    have hq := hi q
    dsimp only at hq ⊢
    by_cases hqp : q = p
    · subst hqp; simp [setF_apply, TS.live]
    · simp only [setF_apply, hqp, if_false]; exact hq

theorem qinv_reachable {P : Plat} {j : JSt} (h : JReachable P j) : QInv j.sched := by
  induction h with
  | boot => exact qinv_init
  | step _ hs ih => exact qinv_step ih hs

/-- The capability state of a reachable job state is a reachable capability
    state, so every theorem of the model above holds of it. -/
theorem base_reachable {P : Plat} {j : JSt} (h : JReachable P j) : Reachable P j.base := by
  induction h with
  | boot => exact Reachable.boot
  | step _ hs ih =>
    cases hs with
    | base hb => exact Reachable.step ih hb
    | stop _ => exact ih
    | cont _ => exact ih
    | wake _ => exact ih
    | claim _ _ => exact ih
    | runOn _ _ => exact ih
    | preempt _ => exact ih
    | sleep _ _ _ => exact ih
    | exit => exact ih

/-! ### The design's properties -/

/-- No step starts a stopped thread: a thread that was not running and is
    running after the step was not flagged. Both paths that make a thread
    run, claim and run_on, are covered. -/
theorem never_starts_stopped {P : Plat} {j j' : JSt} (hs : JStep P j j') {p : Pid}
    (hbefore : j.sched.ts p ≠ .running) (hafter : j'.sched.ts p = .running) :
    j.sched.stopped p = false := by
  cases hs with
  | base _ => exact absurd hafter hbefore
  | stop _ => exact absurd hafter hbefore
  | cont _ => exact absurd hafter hbefore
  | @wake s sc q _ =>
    by_cases hqp : p = q
    · subst hqp; simp [setF_apply] at hafter
    · simp only [setF_apply, hqp, if_false] at hafter; exact absurd hafter hbefore
  | @claim s sc q _ hst =>
    by_cases hqp : p = q
    · subst hqp; exact hst
    · simp only [setF_apply, hqp, if_false] at hafter; exact absurd hafter hbefore
  | @runOn s sc q _ hst =>
    by_cases hqp : p = q
    · subst hqp; exact hst
    · simp only [setF_apply, hqp, if_false] at hafter; exact absurd hafter hbefore
  | @preempt s sc q _ =>
    by_cases hqp : p = q
    · subst hqp; simp [setF_apply] at hafter
    · simp only [setF_apply, hqp, if_false] at hafter; exact absurd hafter hbefore
  | @sleep s sc q t _ ht =>
    by_cases hqp : p = q
    · subst hqp; simp only [setF_apply, if_true] at hafter
      rcases ht with h | h <;> rw [h] at hafter <;> exact absurd hafter (by decide)
    · simp only [setF_apply, hqp, if_false] at hafter; exact absurd hafter hbefore
  | @exit s sc q =>
    by_cases hqp : p = q
    · subst hqp; simp [setF_apply] at hafter
    · simp only [setF_apply, hqp, if_false] at hafter; exact absurd hafter hbefore

/-- A thread is on the run queue at most once. -/
theorem queued_at_most_once {P : Plat} {j : JSt} (h : JReachable P j) (p : Pid) :
    j.sched.queued p ≤ 1 := by
  rw [qinv_reachable h p]; split <;> omega

/-- No wake is lost: a ready thread is queued, stopped or not, so a continue
    has only to clear the flag. -/
theorem ready_queued {P : Plat} {j : JSt} (h : JReachable P j) {p : Pid}
    (hr : j.sched.ts p = .ready) : j.sched.queued p = 1 := by
  rw [qinv_reachable h p, hr]; rfl

/-- A step that changes a stop flag changes nothing else: no thread's
    scheduling state, so a sleeper stays asleep, not the run queue, and not
    the capability state, its IPC state included. -/
theorem flag_change_keeps_state {P : Plat} {j j' : JSt} (hs : JStep P j j')
    (h : j'.sched.stopped ≠ j.sched.stopped) :
    j'.sched.ts = j.sched.ts ∧ j'.sched.queued = j.sched.queued ∧ j'.base = j.base := by
  cases hs with
  | base _ => exact absurd rfl h
  | stop _ => exact ⟨rfl, rfl, rfl⟩
  | cont _ => exact ⟨rfl, rfl, rfl⟩
  | wake _ => exact absurd rfl h
  | claim _ _ => exact absurd rfl h
  | runOn _ _ => exact absurd rfl h
  | preempt _ => exact absurd rfl h
  | sleep _ _ _ => exact absurd rfl h
  | exit => exact absurd rfl h

/-- Only a thread's parent changes its stop flag, for a native thread outside
    the parent's own thread group: a foreign guest's personality stays the only
    authority over it, and no thread stops its own group. -/
theorem job_authorized {P : Plat} {j j' : JSt} (hs : JStep P j j') {p : Pid}
    (h : j'.sched.stopped p ≠ j.sched.stopped p) :
    ∃ caller, j.sched.parent p = some caller ∧ j.sched.guest p = false ∧
      j.sched.group p ≠ j.sched.group caller := by
  cases hs with
  | base _ => exact absurd rfl h
  | @stop s sc caller q hm =>
    by_cases hq : p = q
    · subst hq; exact ⟨caller, hm⟩
    · simp only [setF_apply, hq, if_false] at h; exact absurd rfl h
  | @cont s sc caller q hm =>
    by_cases hq : p = q
    · subst hq; exact ⟨caller, hm⟩
    · simp only [setF_apply, hq, if_false] at h; exact absurd rfl h
  | wake _ => exact absurd rfl h
  | claim _ _ => exact absurd rfl h
  | runOn _ _ => exact absurd rfl h
  | preempt _ => exact absurd rfl h
  | sleep _ _ _ => exact absurd rfl h
  | exit => exact absurd rfl h

end Formal.Cap.Job
