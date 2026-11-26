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

Every step of the capability model is a step here and leaves the layer alone;
every scheduler step leaves the capability state alone. Each scheduler step is
one atomic transition, as the design makes it by taking the thread's state
lock: stop sets the flag and leaves the queue in one step; continue clears it
and queues in one; a wake readies and queues in one. The interleavings the
lock rules out are therefore not steps of this model. That they are ruled out
in the code is what the Kani harnesses the design lists check.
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

structure Sched where
  ts : Pid → TS
  stopped : Pid → Bool
  /-- How many times the thread is on a run queue. -/
  queued : Pid → Nat
  parent : Pid → Option Pid
  /-- A foreign guest's thread: its personality alone controls it. -/
  guest : Pid → Bool

structure JSt where
  base : St
  sched : Sched

/-- Who may stop or continue `p`: its parent, and only for a native thread. -/
def mayJob (sc : Sched) (caller p : Pid) : Prop :=
  sc.parent p = some caller ∧ sc.guest p = false

inductive JStep (P : Plat) : JSt → JSt → Prop
  /-- Any step of the capability model. The scheduler layer is untouched. -/
  | base {s s' : St} {sc : Sched} : Step P s s' → JStep P ⟨s, sc⟩ ⟨s', sc⟩
  /-- `stop`: set the flag, and take the thread off the run queue. Its
      scheduling state is kept: a sleeper stays asleep, a running thread runs
      on until its CPU switches. -/
  | stop {s : St} {sc : Sched} {caller p : Pid} : mayJob sc caller p →
      JStep P ⟨s, sc⟩ ⟨s, { sc with
        stopped := setF sc.stopped p true
        queued := setF sc.queued p 0 }⟩
  /-- `continue`: clear the flag and, if the thread is ready and not already
      queued, queue it, under the one lock. A sleeper or a blocked thread is
      left as it is. -/
  | cont {s : St} {sc : Sched} {caller p : Pid} : mayJob sc caller p →
      JStep P ⟨s, sc⟩ ⟨s, { sc with
        stopped := setF sc.stopped p false
        queued := setF sc.queued p
          (if sc.ts p = .ready ∧ sc.queued p = 0 then 1 else sc.queued p) }⟩
  /-- A wake: a sleeper or blocked thread becomes ready, and is queued only
      when its flag is clear and it is not on a queue already. -/
  | wake {s : St} {sc : Sched} {p : Pid} : (sc.ts p = .sleeping ∨ sc.ts p = .blocked) →
      JStep P ⟨s, sc⟩ ⟨s, { sc with
        ts := setF sc.ts p .ready
        queued := setF sc.queued p
          (if sc.stopped p = false ∧ sc.queued p = 0 then 1 else sc.queued p) }⟩
  /-- A CPU claims a ready thread off its queue; a stopped one it refuses. -/
  | claim {s : St} {sc : Sched} {p : Pid} :
      sc.ts p = .ready → 0 < sc.queued p → sc.stopped p = false →
      JStep P ⟨s, sc⟩ ⟨s, { sc with
        ts := setF sc.ts p .running
        queued := setF sc.queued p (sc.queued p - 1) }⟩
  /-- A preemption or a yield: the running thread is ready again, and goes
      back on a queue unless it was stopped meanwhile. -/
  | preempt {s : St} {sc : Sched} {p : Pid} : sc.ts p = .running →
      JStep P ⟨s, sc⟩ ⟨s, { sc with
        ts := setF sc.ts p .ready
        queued := setF sc.queued p (if sc.stopped p = false then 1 else 0) }⟩
  /-- The running thread sleeps or blocks. -/
  | sleep {s : St} {sc : Sched} {p : Pid} (t : TS) :
      sc.ts p = .running → (t = .sleeping ∨ t = .blocked) →
      JStep P ⟨s, sc⟩ ⟨s, { sc with ts := setF sc.ts p t }⟩
  /-- Teardown, stopped or not: off every queue. -/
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
  guest := fun _ => false

inductive JReachable (P : Plat) : JSt → Prop
  | boot : JReachable P ⟨init P, Sched.init⟩
  | step {j j' : JSt} : JReachable P j → JStep P j j' → JReachable P j'

/-- The queue discipline: a thread is queued at most once; only a ready,
    unstopped thread is queued; and every ready, unstopped thread is. -/
structure QInv (sc : Sched) : Prop where
  atMostOnce : ∀ p, sc.queued p ≤ 1
  onlyReady : ∀ p, 0 < sc.queued p → sc.ts p = .ready ∧ sc.stopped p = false
  noLost : ∀ p, sc.ts p = .ready → sc.stopped p = false → sc.queued p = 1

theorem qinv_init : QInv Sched.init where
  atMostOnce := by intro p; simp [Sched.init]
  onlyReady := by intro p h; simp [Sched.init] at h
  noLost := by intro p h; simp [Sched.init] at h

theorem qinv_step {P : Plat} {j j' : JSt} (hi : QInv j.sched) (hs : JStep P j j') :
    QInv j'.sched := by
  have ⟨h1, h2, h3⟩ := hi
  cases hs with
  | base _ => exact hi
  | @stop s sc caller p _ =>
    dsimp only at h1 h2 h3
    refine ⟨fun q => ?_, fun q hq => ?_, fun q hr hst => ?_⟩ <;> simp only [setF_apply] at * <;>
      by_cases hqp : q = p <;> simp only [hqp, if_true, if_false] at * <;>
      first | omega | exact h1 q | exact h2 q hq | exact h3 q hr hst | simp at hst
  | @cont s sc caller p _ =>
    dsimp only at h1 h2 h3
    refine ⟨fun q => ?_, fun q hq => ?_, fun q hr hst => ?_⟩ <;> simp only [setF_apply] at * <;>
      by_cases hqp : q = p
    · subst hqp; rw [if_pos rfl]
      by_cases hc : (sc.ts q = TS.ready ∧ sc.queued q = 0)
      · rw [if_pos hc]; omega
      · rw [if_neg hc]; exact h1 q
    · simp only [hqp, if_false]; exact h1 q
    · subst hqp; simp only [if_true] at hq ⊢; split at hq
      · rename_i h; exact ⟨h.1, trivial⟩
      · exact ⟨(h2 q hq).1, trivial⟩
    · simp only [hqp, if_false] at hq ⊢; exact h2 q hq
    · subst hqp; simp only [if_true]
      by_cases h0 : sc.queued q = 0
      · simp [hr, h0]
      · have := h1 q; simp only [hr, h0, and_false, if_false]; omega
    · simp only [hqp, if_false] at hst ⊢; exact h3 q hr hst
  | @wake s sc p hw =>
    dsimp only at h1 h2 h3
    have hnr : sc.ts p ≠ .ready := by rcases hw with h | h <;> rw [h] <;> decide
    have hq0 : sc.queued p = 0 := by
      cases h : sc.queued p with
      | zero => rfl
      | succ n => exact absurd (h2 p (by omega)).1 hnr
    refine ⟨fun q => ?_, fun q hq => ?_, fun q hr hst => ?_⟩ <;> simp only [setF_apply] at * <;>
      by_cases hqp : q = p
    · subst hqp; rw [if_pos rfl]
      by_cases hc : (sc.stopped q = false ∧ sc.queued q = 0)
      · rw [if_pos hc]; omega
      · rw [if_neg hc]; omega
    · simp only [hqp, if_false]; exact h1 q
    · subst hqp; simp only [if_true] at hq ⊢; split at hq
      · rename_i h; exact ⟨trivial, h.1⟩
      · omega
    · simp only [hqp, if_false] at hq ⊢; exact h2 q hq
    · subst hqp; simp [hst, hq0]
    · simp only [hqp, if_false] at hr ⊢; exact h3 q hr hst
  | @claim s sc p hr hq hst =>
    dsimp only at h1 h2 h3
    have h1p : sc.queued p = 1 := h3 p hr hst
    refine ⟨fun q => ?_, fun q hq' => ?_, fun q hr' hst' => ?_⟩ <;> simp only [setF_apply] at * <;>
      by_cases hqp : q = p
    · subst hqp; simp only [if_true]; omega
    · simp only [hqp, if_false]; exact h1 q
    · subst hqp; simp only [if_true] at hq'; omega
    · simp only [hqp, if_false] at hq' ⊢; exact h2 q hq'
    · subst hqp; simp at hr'
    · simp only [hqp, if_false] at hr' ⊢; exact h3 q hr' hst'
  | @preempt s sc p hrun =>
    dsimp only at h1 h2 h3
    refine ⟨fun q => ?_, fun q hq => ?_, fun q hr hst => ?_⟩ <;> simp only [setF_apply] at * <;>
      by_cases hqp : q = p
    · subst hqp; simp only [if_true]; split <;> omega
    · simp only [hqp, if_false]; exact h1 q
    · subst hqp; simp only [if_true] at hq ⊢; split at hq
      · rename_i h; exact ⟨trivial, h⟩
      · omega
    · simp only [hqp, if_false] at hq ⊢; exact h2 q hq
    · subst hqp; simp [hst]
    · simp only [hqp, if_false] at hr ⊢; exact h3 q hr hst
  | @sleep s sc p t hrun ht =>
    dsimp only at h1 h2 h3
    refine ⟨h1, fun q hq => ?_, fun q hr hst => ?_⟩ <;> simp only [setF_apply] at * <;>
      by_cases hqp : q = p
    · subst hqp; have := (h2 q hq).1; rw [hrun] at this; exact absurd this (by decide)
    · simp only [hqp, if_false]; exact h2 q hq
    · subst hqp; simp only [if_true] at hr; rcases ht with h | h <;> subst h <;> simp at hr
    · simp only [hqp, if_false] at hr; exact h3 q hr hst
  | @exit s sc p =>
    dsimp only at h1 h2 h3
    refine ⟨fun q => ?_, fun q hq => ?_, fun q hr hst => ?_⟩ <;> simp only [setF_apply] at * <;>
      by_cases hqp : q = p
    · subst hqp; simp
    · simp only [hqp, if_false]; exact h1 q
    · subst hqp; simp at hq
    · simp only [hqp, if_false] at hq ⊢; exact h2 q hq
    · subst hqp; simp at hr
    · simp only [hqp, if_false] at hr ⊢; exact h3 q hr hst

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
    | claim _ _ _ => exact ih
    | preempt _ => exact ih
    | sleep _ _ _ => exact ih
    | exit => exact ih

/-! ### The design's properties -/

/-- A stopped thread is never claimed: it is on no queue. -/
theorem stopped_never_queued {P : Plat} {j : JSt} (h : JReachable P j) {p : Pid}
    (hs : j.sched.stopped p = true) : j.sched.queued p = 0 := by
  have hi := qinv_reachable h
  cases hq : j.sched.queued p with
  | zero => rfl
  | succ n =>
    have := (hi.onlyReady p (by omega)).2
    rw [hs] at this; exact absurd this (by decide)

/-- A thread is on a run queue at most once, whatever wake races a continue. -/
theorem queued_at_most_once {P : Plat} {j : JSt} (h : JReachable P j) (p : Pid) :
    j.sched.queued p ≤ 1 :=
  (qinv_reachable h).atMostOnce p

/-- No wake is lost: a ready thread that is not stopped is on a queue. -/
theorem ready_unstopped_queued {P : Plat} {j : JSt} (h : JReachable P j) {p : Pid}
    (hr : j.sched.ts p = .ready) (hs : j.sched.stopped p = false) :
    j.sched.queued p = 1 :=
  (qinv_reachable h).noLost p hr hs

/-- A step that changes a stop flag changes nothing else that matters: no
    thread's scheduling state, so a sleeper stays asleep and a blocked thread
    stays blocked, and not the capability state, its IPC state included. -/
theorem flag_change_keeps_state {P : Plat} {j j' : JSt} (hs : JStep P j j')
    (h : j'.sched.stopped ≠ j.sched.stopped) :
    j'.sched.ts = j.sched.ts ∧ j'.base = j.base := by
  cases hs with
  | base _ => exact absurd rfl h
  | stop _ => exact ⟨rfl, rfl⟩
  | cont _ => exact ⟨rfl, rfl⟩
  | wake _ => exact absurd rfl h
  | claim _ _ _ => exact absurd rfl h
  | preempt _ => exact absurd rfl h
  | sleep _ _ _ => exact absurd rfl h
  | exit => exact absurd rfl h

/-- Only a thread's parent changes its stop flag, and only for a native
    thread: a foreign guest's personality stays the only authority over it. -/
theorem job_authorized {P : Plat} {j j' : JSt} (hs : JStep P j j') {p : Pid}
    (h : j'.sched.stopped p ≠ j.sched.stopped p) :
    ∃ caller, j.sched.parent p = some caller ∧ j.sched.guest p = false := by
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
  | claim _ _ _ => exact absurd rfl h
  | preempt _ => exact absurd rfl h
  | sleep _ _ _ => exact absurd rfl h
  | exit => exact absurd rfl h

end Formal.Cap.Job
