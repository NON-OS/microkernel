/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The table each thread acts on. A thread is named by a pid; `s.ipc.space t`
is the table it acts on, its own pid for the first thread of a process. Only
`threadJoin`, `threadLeave` and `threadLeaveLeader` write it. The invariant: a thread that has
joined a process acts on the table of a live process and is not itself a
process. So a thread acts only through the table of its own process, and a pid
that has left acts on nothing until it joins again.
-/

import Formal.Cap.Lookup

namespace Formal.Cap

open St

/-- Every joined thread acts on the table of a live process and is no process. -/
def SpaceInv (s : St) : Prop :=
  ∀ t, s.ipc.space t ≠ t → s.maskOf (s.ipc.space t) ≠ none ∧ s.maskOf t = none

theorem spaceinv_init (P : Plat) : SpaceInv (init P) := by
  intro t ht; exact absurd rfl ht

theorem spaceinv_of {s s' : St} (K : SpaceInv s) (hsp : s'.ipc.space = s.ipc.space)
    (hm : ∀ p, s'.maskOf p = s.maskOf p) : SpaceInv s' := by
  intro t ht; rw [hsp] at ht ⊢; rw [hm, hm]; exact K t ht

theorem spaceinv_step {P : Plat} {s s' : St} (K : SpaceInv s) (st : Step P s s') :
    SpaceInv s' := by
  cases st with
  | create c o kind r h => exact spaceinv_of K rfl (fun p => by rw [maskOf_create])
  | copy c hs k hd r => exact spaceinv_of K rfl (fun p => by rw [maskOf_derive])
  | mint c hs k hd r b => exact spaceinv_of K rfl (fun p => by rw [maskOf_derive])
  | transfer c he ke hs k dst => exact spaceinv_of K rfl (fun p => by rw [maskOf_derive])
  | move c hs k hd => exact spaceinv_of K rfl (fun p => by rw [maskOf_move])
  | delete c h k => exact spaceinv_of K rfl (fun p => by rw [maskOf_delete])
  | revoke s' c h k _ R => exact spaceinv_of K (by rw [R.ipc]; rfl) R.mask
  | maskSet p m hp =>
    intro t ht
    change s.ipc.space t ≠ t at ht
    change (maskSetPost s p m).maskOf (s.ipc.space t) ≠ none ∧ (maskSetPost s p m).maskOf t = none
    obtain ⟨a, b⟩ := K t ht
    rw [maskOf_maskSetPost, maskOf_maskSetPost]
    refine ⟨?_, ?_⟩ <;> split <;> simp_all
  | spawn c m child verified o r h _ _ hfr =>
    intro t ht
    change s.ipc.space t ≠ t at ht
    change (spawnPost s c child _ o r h).maskOf (s.ipc.space t) ≠ none ∧
      (spawnPost s c child _ o r h).maskOf t = none
    obtain ⟨a, b⟩ := K t ht
    have htc : t ≠ child := by intro e; subst e; exact ht hfr.1
    rw [maskOf_spawn, maskOf_spawn, if_neg htc]
    refine ⟨?_, b⟩
    split
    · simp
    · exact a
  | exit p _ _ hp =>
    intro t ht
    change s.ipc.space t ≠ t at ht
    change (exitPost s p).maskOf (s.ipc.space t) ≠ none ∧ (exitPost s p).maskOf t = none
    obtain ⟨a, b⟩ := K t ht
    have hsp : s.ipc.space t ≠ p := by
      intro e; have := hp.2 t e; subst this; exact ht e
    rw [maskOf_exit, maskOf_exit, if_neg hsp]
    refine ⟨a, ?_⟩
    split
    · rfl
    · exact b
  | send => exact spaceinv_of K rfl (fun _ => rfl)
  | sendBlock => exact spaceinv_of K rfl (fun _ => rfl)
  | recv => exact spaceinv_of K rfl (fun _ => rfl)
  | recvBlock => exact spaceinv_of K rfl (fun _ => rfl)
  | reply => exact spaceinv_of K rfl (fun _ => rfl)
  | signal => exact spaceinv_of K rfl (fun _ => rfl)
  | wait => exact spaceinv_of K rfl (fun _ => rfl)
  | memCreate c o r h fs =>
    exact spaceinv_of K rfl (fun p => by
      change (createPost s c o .memoryObject r h).maskOf p = _; rw [maskOf_create])
  | asMap => exact spaceinv_of K rfl (fun _ => rfl)
  | asUnmap => exact spaceinv_of K rfl (fun _ => rfl)
  | memSeal => exact spaceinv_of K rfl (fun _ => rfl)
  | setPrio => exact spaceinv_of K rfl (fun _ => rfl)
  | threadJoin c t hc hfr =>
    intro u hu
    change setF s.ipc.space t c u ≠ u at hu
    change s.maskOf (setF s.ipc.space t c u) ≠ none ∧ s.maskOf u = none
    rw [setF_apply] at hu ⊢
    split at hu
    · rename_i e; subst e; rw [if_pos rfl]; exact ⟨hc.1, hfr.2⟩
    · rename_i e; rw [if_neg e]; exact K u hu
  | threadLeave t _ =>
    intro u hu
    change setF s.ipc.space t t u ≠ u at hu
    change s.maskOf (setF s.ipc.space t t u) ≠ none ∧ s.maskOf u = none
    rw [setF_apply] at hu ⊢
    split at hu
    · rename_i e; subst e; exact absurd rfl hu
    · rename_i e; rw [if_neg e]; exact K u hu
  | threadLeaveLeader t _ _ =>
    intro u hu
    change setF s.ipc.space t t u ≠ u at hu
    change s.maskOf (setF s.ipc.space t t u) ≠ none ∧ s.maskOf u = none
    rw [setF_apply] at hu ⊢
    split at hu
    · rename_i e; subst e; exact absurd rfl hu
    · rename_i e; rw [if_neg e]; exact K u hu

theorem spaceinv_reachable {P : Plat} {s : St} (h : Reachable P s) : SpaceInv s := by
  induction h with
  | boot => exact spaceinv_init P
  | step _ st ih => exact spaceinv_step ih st

end Formal.Cap
