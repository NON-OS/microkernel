/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Locality of what the kernel keeps per process beside its table, with the
actor named: its class mask, its scheduling maximum and its count of objects
made.

`proc_by`: a step taken by process `a` changes one of these for process `q`
only when `a` is `q`, or `q` was not live (a spawn makes it).
-/

import Formal.Cap.Actor

namespace Formal.Cap

open St

/-- The class mask, scheduling maximum or object count of `q` differs. -/
def ProcChanged (s s' : St) (q : Pid) : Prop :=
  s.maskOf q ≠ s'.maskOf q ∨ s.sched.maxLvl q ≠ s'.sched.maxLvl q ∨ s.made q ≠ s'.made q

theorem proc_same {s s' : St} (h1 : ∀ p, s'.maskOf p = s.maskOf p)
    (h2 : s'.sched.maxLvl = s.sched.maxLvl) (h3 : s'.made = s.made) {q : Pid}
    (hc : ProcChanged s s' q) : False := by
  rcases hc with h | h | h
  · exact h (h1 q).symm
  · exact h (congrFun h2 q).symm
  · exact h (congrFun h3 q).symm

theorem proc_by {P : Plat} {s s' : St} {st : Step P s s'} {a : Pid} (hb : StepBy st a) {q : Pid}
    (hc : ProcChanged s s' q) : a = q ∨ s.maskOf q = none := by
  cases hb with
  | copy | mint | transfer => exact (proc_same (fun p => maskOf_derive _ _ _ _ _ _ p) rfl rfl hc).elim
  | move => exact (proc_same (fun p => maskOf_move _ _ _ _ p) rfl rfl hc).elim
  | delete => exact (proc_same (fun p => maskOf_delete _ _ _ p) rfl rfl hc).elim
  | @revoke _ _ h0 k hk R hrun =>
    exact (proc_same R.mask (by rw [R.sched]) R.made hc).elim
  | send | sendBlock | recv | recvBlock | reply | signal | wait | asMap | asUnmap | memSeal
    | setPrio | threadJoin | threadLeave | threadLeaveLeader =>
    exact (proc_same (fun _ => rfl) rfl rfl hc).elim
  | @create _ o kind r h =>
    apply Classical.byContradiction; intro hne
    rcases hc with h1 | h1 | h1
    · exact h1 (maskOf_create _ _ _ _ _ _ q).symm
    · exact h1 rfl
    · apply h1; simp only [createPost, charge, St.tick, St.put]
      have hq : q ≠ a := fun e => hne (Or.inl e.symm)
      split <;> simp [setF_apply, hq]
  | @memCreate _ o r h fs =>
    apply Classical.byContradiction; intro hne
    rcases hc with h1 | h1 | h1
    · exact h1 (maskOf_create _ _ _ Kind.memoryObject _ _ q).symm
    · exact h1 rfl
    · apply h1; simp only [memCreatePost, createPost, charge, St.tick, St.put]
      have hq : q ≠ a := fun e => hne (Or.inl e.symm)
      split <;> simp [setF_apply, hq]
  | @spawn _ m child verified o r h hm _ hfr =>
    apply Classical.byContradiction; intro hne
    have hq : q ≠ child := fun e => hne (Or.inr (e ▸ hfr.2))
    rcases hc with h1 | h1 | h1
    · apply h1; rw [maskOf_spawn, if_neg hq]
    · apply h1; simp [spawnPost, St.tick, St.put, setF_apply, hq]
    · apply h1; simp [spawnPost, St.tick, St.put, setF_apply, hq]
  | @exit _ hp =>
    apply Classical.byContradiction; intro hne
    have hq : q ≠ a := fun e => hne (Or.inl e.symm)
    rcases hc with h1 | h1 | h1
    · apply h1; rw [maskOf_exit, if_neg hq]
    · exact h1 rfl
    · apply h1; simp [exitPost, setF_apply, hq]
  | @maskSet _ m =>
    apply Classical.byContradiction; intro hne
    have hq : q ≠ a := fun e => hne (Or.inl e.symm)
    rcases hc with h1 | h1 | h1
    · apply h1; rw [maskOf_maskSetPost, if_neg hq]
    · exact h1 rfl
    · exact h1 rfl

end Formal.Cap
