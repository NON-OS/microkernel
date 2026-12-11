/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`cap_revoke` as a computation, and the proof that it does what the
specification says. The specification states revoke as a relation over the
transitive closure of the derivation links; this file walks the links with a
bound and shows the bound is always enough, because a parent is strictly older
than its child and every capability is younger than the clock. That bound is
the termination argument the design asks for ("the proof obligation is that the
links stay a forest and that `Revoke` terminates").
-/

import Formal.Cap.Inv

namespace Formal.Cap

open St

/-- Is `x` derived from `a`, following at most `n` links. -/
def isDesc (s : St) : Nat → Slot → Slot → Bool
  | 0, _, _ => false
  | n + 1, x, a =>
    match s.lookup x with
    | none => false
    | some k =>
      match k.parent with
      | none => false
      | some y => y == a || isDesc s n y a

theorem desc_occupied {s : St} {x a : Slot} (h : Desc s x a) : ∃ k, s.lookup x = some k := by
  cases h with
  | child hk _ => exact ⟨_, hk⟩
  | trans hk _ _ => exact ⟨_, hk⟩

theorem isDesc_sound (s : St) : ∀ n x a, isDesc s n x a = true → Desc s x a := by
  intro n
  induction n with
  | zero => intro x a h; cases h
  | succ n ih =>
    intro x a h
    unfold isDesc at h
    split at h
    · cases h
    · rename_i k hk
      split at h
      · cases h
      · rename_i y hy
        cases hya : (y == a)
        · rw [hya, Bool.false_or] at h
          exact Desc.trans hk hy (ih y a h)
        · have : y = a := by simpa using hya
          subst this
          exact Desc.child hk hy

theorem isDesc_complete {P : Plat} {s : St} (I : Inv P s) {x a : Slot} (h : Desc s x a) :
    ∀ k, s.lookup x = some k → ∀ n, k.born < n → isDesc s n x a = true := by
  induction h with
  | child hk hp =>
    intro k hk' n hn
    rw [hk] at hk'; cases hk'
    match n, hn with
    | n + 1, _ => unfold isDesc; rw [hk]; simp only [hp]; simp
  | trans hk hp _ ih =>
    intro k hk' n hn
    rw [hk] at hk'; cases hk'
    obtain ⟨k', hk', _, _, _, hb⟩ := I.link _ _ _ hk hp
    match n, hn with
    | n + 1, hn =>
      unfold isDesc; rw [hk]; simp only [hp]
      rw [ih k' hk' n (by omega)]; simp

/-- With the clock as the bound, the walk decides derivation exactly. -/
theorem isDesc_iff {P : Plat} {s : St} (I : Inv P s) (x a : Slot) :
    isDesc s s.clock x a = true ↔ Desc s x a := by
  constructor
  · exact isDesc_sound s _ x a
  · intro h
    obtain ⟨k, hk⟩ := desc_occupied h
    exact isDesc_complete I h k hk _ (I.born x k hk)

/-- `cap_revoke(a)`: clear every slot the walk finds derived from `a`. -/
def revokeExec (s : St) (a : Slot) : St :=
  let s1 := s.mapCaps fun x c => if isDesc s s.clock x a then none else some c
  { s1 with ipc := cancelGone s1 s.ipc }.tick

theorem lookup_revokeExec (s : St) (a x : Slot) :
    (revokeExec s a).lookup x = if isDesc s s.clock x a then none else s.lookup x := by
  show (s.mapCaps fun x c => if isDesc s s.clock x a then none else some c).lookup x = _
  rw [lookup_mapCaps]
  cases s.lookup x with
  | none => split <;> rfl
  | some c => simp only [Option.some_bind]

/-- **The computation meets the specification.** -/
theorem revokeExec_spec {P : Plat} {s : St} (I : Inv P s) (a : Slot) :
    RevokePost s (revokeExec s a) a where
  mask := by
    intro p
    show (s.mapCaps fun x c => if isDesc s s.clock x a then none else some c).maskOf p = _
    rw [maskOf_mapCaps]
  sub := by
    intro x k hk
    rw [lookup_revokeExec] at hk
    split at hk
    · cases hk
    · exact hk
  cleared := by
    intro x hd
    rw [lookup_revokeExec, if_pos ((isDesc_iff I x a).2 hd)]
  kept := by
    intro x hnd
    rw [lookup_revokeExec]
    have : isDesc s s.clock x a = false := by
      cases h : isDesc s s.clock x a
      · rfl
      · exact absurd ((isDesc_iff I x a).1 h) hnd
    rw [this]; rfl
  created := rfl
  procObj := rfl
  clock := rfl
  ipc := rfl
  mem := rfl
  sched := rfl

/-- So the revoke step is never vacuous: from any reachable state, revoking a
    slot the caller holds, while one of its threads is running, is a step. -/
theorem revoke_enabled {P : Plat} {s : St} (I : Inv P s) {c : Pid} {h : Handle} {k : Cap}
    (hk : s.lookup ⟨c, h⟩ = some k) (hr : Acts s c) :
    Step P s (revokeExec s ⟨c, h⟩) :=
  Step.revoke s _ c h k hk (revokeExec_spec I _) hr

end Formal.Cap
