/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Noninterference between a separated set of processes and the rest (F-7).**
Two runs start in states a separated set `D` sees alike. In each, processes
outside `D` take any steps, in any number and order, and the members of `D`
make the same calls in the same order (`Paired`). Then `D` sees the two end
states alike (`noninterference`): nothing a process outside `D` does, and
nothing it leaves undone, reaches what `D` sees.

The premises state what the theorem does not cover. `Sep`, `MapSep` and
`Owned` hold of both start states: no outsider holds an object a member
holds or has a reply owed across the boundary, no outsider holds a memory
object mapped in an address space of a member, no outsider has a thread at a
pid of `D`. An outsider step takes no free pid of `D`. The member calls are
taken in both runs: that a call succeeds in one run and not in the other,
because a fresh object, pid, slot or frame it names is taken, is outside
the statement. The model has no time, no scheduler order, no devices and one
processor.
-/

import Formal.Cap.StepCons
import Formal.Cap.MapSepStep

namespace Formal.Cap

open St

/-- The invariants and the separation of `D`, kept along a run. -/
structure Closed (P : Plat) (D : Pid → Prop) (s : St) : Prop where
  inv : Inv P s
  ipc : IpcInv P s
  space : SpaceInv s
  blank : Blank s
  mem : MemInv s
  sep : Sep s D
  maps : MapSep s D
  owned : Owned s D

theorem closed_step {P : Plat} {D : Pid → Prop} {s s' : St} (C : Closed P D s)
    {st : Step P s s'} {a : Pid} (hb : StepBy st a)
    (h : D a ∨ ∀ q, D q → Fresh s q → Fresh s' q) : Closed P D s' :=
  ⟨inv_step C.inv st, ipcinv_step C.inv C.ipc st, spaceinv_step C.space st,
    blank_step C.inv C.blank st, meminv_step C.mem st, sep_step C.inv C.ipc st C.sep,
    mapsep_step C.inv C.ipc C.blank C.sep C.maps st, owned_step C.owned hb h⟩

/-- The process a label names is a member in both states. -/
theorem actor_view {D : Pid → Prop} {s t : St} (V : View D s t) {l : Act} (h : D (l.actor s)) :
    D (l.actor t) := by
  cases l <;> first
    | exact h
    | (simp only [Act.actor] at h ⊢; rw [V.space _ (Or.inl h)]; exact h)

/-- Two runs from `s` and `t`: steps outside `D` that take no free pid of
    `D`, in either run, and the same calls by members, in both. -/
inductive Paired (P : Plat) (D : Pid → Prop) (s t : St) : St → St → Prop
  | refl : Paired P D s t s t
  | left {s1 t1 s2 : St} {a : Pid} {st : Step P s1 s2} : Paired P D s t s1 t1 → StepBy st a →
      ¬ D a → (∀ q, D q → Fresh s1 q → Fresh s2 q) → Paired P D s t s2 t1
  | right {s1 t1 t2 : St} {a : Pid} {st : Step P t1 t2} : Paired P D s t s1 t1 → StepBy st a →
      ¬ D a → (∀ q, D q → Fresh t1 q → Fresh t2 q) → Paired P D s t s1 t2
  | both {s1 t1 s2 t2 : St} {l : Act} {st1 : Step P s1 s2} {st2 : Step P t1 t2} :
      Paired P D s t s1 t1 → Does st1 l → Does st2 l → D (l.actor s1) → Paired P D s t s2 t2

theorem paired_all {P : Plat} {D : Pid → Prop} {s t s' t' : St} (r : Paired P D s t s' t')
    (Cs : Closed P D s) (Ct : Closed P D t) (V : View D s t) :
    Closed P D s' ∧ Closed P D t' ∧ View D s' t' := by
  induction r with
  | refl => exact ⟨Cs, Ct, V⟩
  | left _ hb ha N ih =>
    obtain ⟨C1, C2, V1⟩ := ih
    exact ⟨closed_step C1 hb (Or.inr N), C2, view_symm (view_out (view_symm V1) C1.inv C1.ipc
      C1.space hb ha C1.sep C1.maps C1.owned N)⟩
  | right _ hb ha N ih =>
    obtain ⟨C1, C2, V1⟩ := ih
    exact ⟨C1, closed_step C2 hb (Or.inr N),
      view_out V1 C2.inv C2.ipc C2.space hb ha C2.sep C2.maps C2.owned N⟩
  | both _ d1 d2 hD ih =>
    obtain ⟨C1, C2, V1⟩ := ih
    exact ⟨closed_step C1 (does_by d1) (Or.inl hD),
      closed_step C2 (does_by d2) (Or.inl (actor_view V1 hD)),
      step_consistent ⟨V1, C1.inv, C1.ipc, C1.space, C1.blank, C1.mem, C1.sep, C2.inv, C2.ipc,
        C2.space, C2.blank, C2.mem, C2.sep⟩ d1 d2 hD⟩

/-- **Noninterference.** -/
theorem noninterference {P : Plat} {D : Pid → Prop} {s t s' t' : St} (hs : Reachable P s)
    (ht : Reachable P t) (Ss : Sep s D) (Ts : Sep t D) (Ms : MapSep s D) (Mt : MapSep t D)
    (Os : Owned s D) (Ot : Owned t D) (V : View D s t) (r : Paired P D s t s' t') :
    View D s' t' :=
  (paired_all r
    ⟨inv_reachable hs, ipcinv_reachable hs, spaceinv_reachable hs, blank_reachable hs,
      meminv_reachable hs, Ss, Ms, Os⟩
    ⟨inv_reachable ht, ipcinv_reachable ht, spaceinv_reachable ht, blank_reachable ht,
      meminv_reachable ht, Ts, Mt, Ot⟩ V).2.2

end Formal.Cap
