/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Threads and band scheduling in the target capability core (M1d).

A thread object has a level, the urgency of a band. `thread_set_priority` sets it
through a Thread capability with the Priority right, up to the maximum of the caller. The maximum of a process is fixed when it is created, to that of its creator,
and init starts at the top. The theorems:

- `sched_priority_bound`: a step that changes the level of a thread is a
  `thread_set_priority` by a running holder of that thread with the Priority
  right, and the new level is at most the maximum of that holder.
- `max_inherited`: a process maximum changes only when it is created, and
  becomes those of its creator. So the maximum of no process is ever above that of init.
- `level_bounded`: in every reachable state every thread level and every
  the maximum of the process is at most `P.topLvl`.
- `pick_highest`: the choice of the scheduler among ready threads is one of them,
  and no ready thread is more urgent; among equals the first is taken, which
  with the ready list rotated after each pick is round robin in a band.

This is the specification, not the code. `src/process/scheduler` runs five
bands from a process `Priority` field today; the Thread object and the
call are the phase-3 target (`08-target-syscall-surface.md`, `KTPR`).
-/

import Formal.Cap.Inv

namespace Formal.Cap

/-- What every reachable state satisfies of the scheduler. -/
structure SchedInv (P : Plat) (s : St) : Prop where
  maxTop : ∀ p, s.sched.maxLvl p ≤ P.topLvl
  lvlTop : ∀ t, s.sched.lvl t ≤ P.topLvl

theorem schedinv_init (P : Plat) : SchedInv P (init P) where
  maxTop := by intro p; show (if p = 1 then P.topLvl else 0) ≤ P.topLvl; split <;> omega
  lvlTop := by intro t; exact Nat.zero_le _

theorem schedinv_of_sched {P : Plat} {s s' : St} (J : SchedInv P s) (h : s'.sched = s.sched) :
    SchedInv P s' where
  maxTop := by rw [h]; exact J.maxTop
  lvlTop := by rw [h]; exact J.lvlTop

/-- The steps that touch the scheduler, and how. Every other step leaves it
    as it was. -/
theorem sched_of_step {P : Plat} {s s' : St} (st : Step P s s') :
    s'.sched = s.sched ∨
    (∃ c child, s.maskOf c ≠ none ∧ s.maskOf child = none ∧
      s'.sched = { s.sched with maxLvl := setF s.sched.maxLvl child (s.sched.maxLvl c) }) ∨
    (∃ c h k l, Acts s c ∧ s.lookup ⟨c, h⟩ = some k ∧ k.kind = .thread ∧
      has k.rights P.prioRight = true ∧ l ≤ s.sched.maxLvl c ∧
      s'.sched = { s.sched with lvl := setF s.sched.lvl k.obj l }) := by
  cases st with
  | spawn c m child verified o r h hm _ hch =>
    exact Or.inr (Or.inl ⟨c, child, by rw [hm]; simp, hch.2, rfl⟩)
  | setPrio c h k l hc hk hkind hr hl => exact Or.inr (Or.inr ⟨c, h, k, l, hc, hk, hkind, hr, hl, rfl⟩)
  | revoke s' c h k _ R => exact Or.inl R.sched
  | create | copy | mint | transfer | move | delete | exit | send | sendBlock | recv
    | recvBlock | reply | signal | wait | memCreate | asMap | asUnmap | memSeal | threadJoin
    | threadLeave | threadLeaveLeader | maskSet => exact Or.inl rfl

theorem schedinv_step {P : Plat} {s s' : St} (J : SchedInv P s) (st : Step P s s') :
    SchedInv P s' := by
  rcases sched_of_step st with h | ⟨c, child, _, _, h⟩ | ⟨c, _, k, l, _, _, _, _, hl, h⟩
  · exact schedinv_of_sched J h
  · refine ⟨fun p => ?_, fun t => ?_⟩ <;> rw [h]
    · show setF s.sched.maxLvl child (s.sched.maxLvl c) p ≤ _
      rw [setF_apply]; split
      · exact J.maxTop c
      · exact J.maxTop p
    · exact J.lvlTop t
  · refine ⟨fun p => ?_, fun t => ?_⟩ <;> rw [h]
    · exact J.maxTop p
    · show setF s.sched.lvl k.obj l t ≤ _
      rw [setF_apply]; split
      · exact Nat.le_trans hl (J.maxTop c)
      · exact J.lvlTop t

theorem schedinv_reachable {P : Plat} {s : St} (h : Reachable P s) : SchedInv P s := by
  induction h with
  | boot => exact schedinv_init P
  | step _ st ih => exact schedinv_step ih st

/-- **No thread is more urgent than init maximum**, and no process may
    make one so. -/
theorem level_bounded {P : Plat} {s : St} (h : Reachable P s) (t : ObjRef) (p : Pid) :
    s.sched.lvl t ≤ P.topLvl ∧ s.sched.maxLvl p ≤ P.topLvl :=
  ⟨(schedinv_reachable h).lvlTop t, (schedinv_reachable h).maxTop p⟩

/-- **A thread level never exceeds its setter maximum.** A step that
    changes the level of a thread was taken by a running process holding that
    thread with the Priority right, and the new level is at most that
    the maximum of the process. -/
theorem sched_priority_bound {P : Plat} {s s' : St} (st : Step P s s') {t : ObjRef}
    (hch : s'.sched.lvl t ≠ s.sched.lvl t) :
    ∃ c h k, Acts s c ∧ s.lookup ⟨c, h⟩ = some k ∧ k.obj = t ∧
      k.kind = .thread ∧ has k.rights P.prioRight = true ∧
      s'.sched.lvl t ≤ s.sched.maxLvl c := by
  rcases sched_of_step st with e | ⟨c, child, _, _, e⟩ | ⟨c, h, k, l, hc, hk, hkind, hr, hl, e⟩
  · rw [e] at hch; exact absurd rfl hch
  · rw [e] at hch; exact absurd rfl hch
  · have hv : s'.sched.lvl t = setF s.sched.lvl k.obj l t := by rw [e]
    rw [hv, setF_apply] at hch
    split at hch
    · rename_i ht
      subst ht
      refine ⟨c, h, k, hc, hk, rfl, hkind, hr, ?_⟩
      rw [hv, setF_same]; exact hl
    · exact absurd rfl hch

/-- **A maximum is inherited, never raised.** A step that changes a
    the maximum of the process creates that process, and gives it those of its live creator. -/
theorem max_inherited {P : Plat} {s s' : St} (st : Step P s s') {p : Pid}
    (hch : s'.sched.maxLvl p ≠ s.sched.maxLvl p) :
    ∃ c, s.maskOf c ≠ none ∧ s.maskOf p = none ∧ s'.sched.maxLvl p = s.sched.maxLvl c := by
  rcases sched_of_step st with e | ⟨c, child, hc, hn, e⟩ | ⟨_, _, _, _, _, _, _, _, _, e⟩
  · rw [e] at hch; exact absurd rfl hch
  · have hv : s'.sched.maxLvl p = setF s.sched.maxLvl child (s.sched.maxLvl c) p := by rw [e]
    rw [hv, setF_apply] at hch
    split at hch
    · rename_i hp
      subst hp
      refine ⟨c, hc, hn, ?_⟩
      rw [hv, setF_same]
    · exact absurd rfl hch
  · rw [e] at hch; exact absurd rfl hch

/-! ### The choice among ready threads -/

/-- The first of the most urgent threads of `ready`. -/
def pick (lvl : ObjRef → Nat) : List ObjRef → Option ObjRef
  | [] => none
  | t :: ts =>
    match pick lvl ts with
    | none => some t
    | some u => if lvl t < lvl u then some u else some t

theorem pick_some (lvl : ObjRef → Nat) : ∀ (ready : List ObjRef), ready ≠ [] →
    ∃ t, pick lvl ready = some t
  | [], h => absurd rfl h
  | t :: ts, _ => by
    unfold pick
    cases pick lvl ts with
    | none => exact ⟨t, rfl⟩
    | some u => by_cases hlt : lvl t < lvl u <;> simp [hlt]

/-- **The pick is ready, and nothing ready is more urgent.** -/
theorem pick_highest (lvl : ObjRef → Nat) : ∀ (ready : List ObjRef) (t : ObjRef),
    pick lvl ready = some t → t ∈ ready ∧ ∀ u ∈ ready, lvl u ≤ lvl t
  | [], _, h => by cases h
  | x :: xs, t, h => by
    unfold pick at h
    cases hp : pick lvl xs with
    | none =>
      rw [hp] at h; cases h
      have : xs = [] := by
        cases xs with
        | nil => rfl
        | cons y ys => obtain ⟨_, hy⟩ := pick_some lvl (y :: ys) (by simp); rw [hp] at hy; cases hy
      subst this
      exact ⟨by simp, by simp⟩
    | some u =>
      rw [hp] at h
      obtain ⟨hu, hmax⟩ := pick_highest lvl xs u hp
      by_cases hlt : lvl x < lvl u
      · simp only [hlt, if_true] at h; cases h
        refine ⟨List.mem_cons_of_mem _ hu, fun v hv => ?_⟩
        rcases List.mem_cons.1 hv with e | e
        · subst e; exact Nat.le_of_lt hlt
        · exact hmax v e
      · simp only [hlt, if_false] at h; cases h
        refine ⟨by simp, fun v hv => ?_⟩
        rcases List.mem_cons.1 hv with e | e
        · subst e; exact Nat.le_refl _
        · exact Nat.le_trans (hmax v e) (Nat.le_of_not_lt hlt)

end Formal.Cap
