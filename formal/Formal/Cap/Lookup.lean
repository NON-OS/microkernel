/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What every capability call does to each slot and to each class mask. Every
proof about the calls goes through these.
-/

import Formal.Cap.Spec

namespace Formal.Cap

open St

theorem reparent_obj (x : Slot) (np : Option Slot) (k : Cap) : (reparent x np k).obj = k.obj := by
  unfold reparent; split <;> rfl
theorem reparent_kind (x : Slot) (np : Option Slot) (k : Cap) : (reparent x np k).kind = k.kind := by
  unfold reparent; split <;> rfl
theorem reparent_rights (x : Slot) (np : Option Slot) (k : Cap) :
    (reparent x np k).rights = k.rights := by
  unfold reparent; split <;> rfl
theorem reparent_born (x : Slot) (np : Option Slot) (k : Cap) : (reparent x np k).born = k.born := by
  unfold reparent; split <;> rfl
theorem reparent_badge (x : Slot) (np : Option Slot) (k : Cap) :
    (reparent x np k).badge = k.badge := by
  unfold reparent; split <;> rfl
theorem reparent_parent_hit {x : Slot} {np : Option Slot} {k : Cap} (h : k.parent = some x) :
    (reparent x np k).parent = np := by
  unfold reparent; rw [if_pos h]
theorem reparent_parent_miss {x : Slot} {np : Option Slot} {k : Cap} (h : k.parent ≠ some x) :
    (reparent x np k).parent = k.parent := by
  unfold reparent; rw [if_neg h]

theorem lookup_some_eq {o : Option Cap} {k : Cap} (h : o = some k) (f : Cap → Cap) :
    o.bind (fun c => some (f c)) = some (f k) := by rw [h]; rfl

theorem bind_some_inv {o : Option Cap} {f : Cap → Cap} {k : Cap}
    (h : o.bind (fun c => some (f c)) = some k) : ∃ k0, o = some k0 ∧ k = f k0 := by
  cases o with
  | none => cases h
  | some k0 => exact ⟨k0, rfl, (Option.some.inj h).symm⟩

theorem bind_none_iff {o : Option Cap} {f : Cap → Cap} :
    o.bind (fun c => some (f c)) = none ↔ o = none := by
  cases o <;> simp

/-! ### create -/

theorem lookup_create {s : St} {c : Pid} {o : ObjRef} {kind : Kind} {r : Rights} {h : Handle}
    (hc : s.maskOf c ≠ none) (x : Slot) :
    (createPost s c o kind r h).lookup x =
      if x = ⟨c, h⟩ then some (Cap.root o kind r s.clock) else s.lookup x := by
  unfold createPost
  rw [lookup_tick]
  exact lookup_put { s with created := setF s.created o (some (kind, r)) } ⟨c, h⟩ x _ hc

theorem maskOf_create (s : St) (c : Pid) (o : ObjRef) (kind : Kind) (r : Rights) (h : Handle)
    (p : Pid) : (createPost s c o kind r h).maskOf p = s.maskOf p := by
  unfold createPost; rw [maskOf_tick, maskOf_put]; rfl

/-! ### derive (copy, mint, transfer) -/

theorem lookup_derive {s : St} {src dst : Slot} {k : Cap} {r : Rights} {b : Badge}
    (hd : s.maskOf dst.pid ≠ none) (x : Slot) :
    (derivePost s src dst k r b).lookup x =
      if x = dst then some { k with rights := r, badge := b, parent := some src, born := s.clock }
      else s.lookup x := by
  unfold derivePost; rw [lookup_tick]; exact lookup_put s dst x _ hd

theorem maskOf_derive (s : St) (src dst : Slot) (k : Cap) (r : Rights) (b : Badge) (p : Pid) :
    (derivePost s src dst k r b).maskOf p = s.maskOf p := by
  unfold derivePost; rw [maskOf_tick, maskOf_put]

/-! ### move -/

theorem lookup_move {s : St} {src dst : Slot} {k : Cap}
    (hd : s.maskOf dst.pid ≠ none) (hs : s.maskOf src.pid ≠ none) (x : Slot) :
    (movePost s src dst k).lookup x =
      if x = dst then some k
      else if x = src then none
      else (s.lookup x).bind (fun c => some (reparent src (some dst) c)) := by
  unfold movePost
  rw [lookup_tick, lookup_cancelled]
  have hd' : ((s.mapCaps fun _ c => some (reparent src (some dst) c)).put src none).maskOf dst.pid
      ≠ none := by rw [maskOf_put, maskOf_mapCaps]; exact hd
  have hs' : (s.mapCaps fun _ c => some (reparent src (some dst) c)).maskOf src.pid ≠ none := by
    rw [maskOf_mapCaps]; exact hs
  rw [lookup_put _ dst x _ hd', lookup_put _ src x _ hs', lookup_mapCaps]

theorem maskOf_move (s : St) (src dst : Slot) (k : Cap) (p : Pid) :
    (movePost s src dst k).maskOf p = s.maskOf p := by
  unfold movePost; rw [maskOf_tick, maskOf_cancelled, maskOf_put, maskOf_put, maskOf_mapCaps]

/-! ### delete -/

theorem lookup_delete {s : St} {x0 : Slot} {k : Cap} (h0 : s.maskOf x0.pid ≠ none) (x : Slot) :
    (deletePost s x0 k).lookup x =
      if x = x0 then none else (s.lookup x).bind (fun c => some (reparent x0 k.parent c)) := by
  unfold deletePost
  rw [lookup_tick, lookup_cancelled]
  have h0' : (s.mapCaps fun _ c => some (reparent x0 k.parent c)).maskOf x0.pid ≠ none := by
    rw [maskOf_mapCaps]; exact h0
  rw [lookup_put _ x0 x _ h0', lookup_mapCaps]

theorem maskOf_delete (s : St) (x0 : Slot) (k : Cap) (p : Pid) :
    (deletePost s x0 k).maskOf p = s.maskOf p := by
  unfold deletePost; rw [maskOf_tick, maskOf_cancelled, maskOf_put, maskOf_mapCaps]

/-! ### spawn -/

theorem maskOf_spawn (s : St) (c child : Pid) (m : Caps) (o : ObjRef) (r : Rights) (h : Handle)
    (p : Pid) :
    (spawnPost s c child m o r h).maskOf p = if p = child then some m else s.maskOf p := by
  unfold spawnPost
  rw [maskOf_tick, maskOf_put]
  unfold maskOf
  simp only [setF_apply]
  split <;> rfl

theorem lookup_spawn {s : St} {c child : Pid} {m : Caps} {o : ObjRef} {r : Rights} {h : Handle}
    (hc : s.maskOf c ≠ none) (hch : c ≠ child) (x : Slot) :
    (spawnPost s c child m o r h).lookup x =
      if x = ⟨c, h⟩ then some (Cap.root o .process r s.clock)
      else if x.pid = child then none else s.lookup x := by
  unfold spawnPost
  rw [lookup_tick]
  have hc' : ({ s with
      procs := setF s.procs child (some { mask := m, table := fun _ => none })
      created := setF s.created o (some (.process, r))
      procObj := setF s.procObj o (some child)
      sched := { s.sched with maxLvl := setF s.sched.maxLvl child (s.sched.maxLvl c) }
      made := setF s.made child 0 } : St).maskOf c
        ≠ none := by
    unfold maskOf at hc ⊢; simp only [setF_apply, if_neg hch]; exact hc
  rw [lookup_put _ ⟨c, h⟩ x _ hc']
  split
  · rfl
  · unfold lookup; simp only [setF_apply]
    split
    · rfl
    · rfl

/-! ### exit -/

theorem lookup_exit (s : St) (p : Pid) (x : Slot) :
    (exitPost s p).lookup x = if x.pid = p then none else s.lookup x := by
  unfold exitPost
  rw [lookup_tick]
  unfold lookup
  simp only [setF_apply]
  split <;> rfl

theorem maskOf_exit (s : St) (p q : Pid) :
    (exitPost s p).maskOf q = if q = p then none else s.maskOf q := by
  unfold exitPost
  rw [maskOf_tick]
  unfold maskOf
  simp only [setF_apply]
  split <;> rfl

end Formal.Cap
