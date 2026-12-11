/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The last member leave refines `threadLeave`, the Deletes and `exit`.**
`leave_last_refines`: a leave that closes the table of the group (it returns
`true`) is `Step.threadLeave` (or `threadLeaveLeader`, when the last member
is the leader) followed by `close` chain of `Step.delete` and `Step.exit`,
from the state the leave starts in. `leave_any` gives the state `hm` the
leave reaches before it closes; the shape lemmas (`abandon_shape`,
`reset_shape`, `space_set_shape`) give `close_refines` its kernel premises
there, and the specification premises at `hm` follow from those at the
start, through `threadLeavePost`.

The premises beyond `leave_post`, by name:
* `hinv`, `J`: `Formal.Cap.Inv` and `IpcInv` of the start.
* `hblk`, `G`, `hL`, `hclk`, `hg`: as for `close_refines`, at the start.
* `hsp`, `hlive`: the leaving thread acts on the table of the group, which is
  live.
* `hlead`, `hown`, `hin`: the pid of the group is running and acts on the
  group table, and it and the leaving thread are the only threads that
  do, and nothing waits in the inbox of the group pid: the state in which the
  last member of a group ends.
-/

import NonosExtraction.CapCoreResetShapeRefinement
import NonosExtraction.CapCoreCloseExitRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem Steps.trans {P : Formal.Cap.Plat} {a b c : Formal.Cap.St} (h1 : Steps P a b)
    (h2 : Steps P b c) : Steps P a c := by
  induction h2 with
  | refl => exact h1
  | tail _ st ih => exact Steps.tail ih st

theorem set_get {α : Type} (l : List α) (t q : Nat) (v x : α) (h : (l.set t v)[q]? = some x) :
    x = v ∨ l[q]? = some x := by
  rw [List.getElem?_set] at h
  split at h
  · split at h
    · injection h with h; exact Or.inl h.symm
    · cases h
  · exact Or.inr h

theorem relTh_get (th : List TSt) (o : Option (Option Std.U32)) (t q : Nat) (x : TSt)
    (h : (relTh th o t)[q]? = some x) : x = .Running ∨ th[q]? = some x := by
  rcases o with _ | _ | c <;> unfold relTh at h <;> simp only at h
  · exact set_get _ _ _ _ _ h
  · exact set_get _ _ _ _ _ h
  · rcases set_get _ _ _ _ _ h with e | e
    · exact Or.inl e
    · exact set_get _ _ _ _ _ e

set_option maxHeartbeats 4000000 in
/-- **The last member leave**: `threadLeave` (or `threadLeaveLeader`),
    then, if the owner of the group closes, `close` Deletes and `exit`. -/
theorem leave_last_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (hL : h.ipc.th.val.length ≤ 2 ^ 32)
    (ht : tid.val < h.ipc.th.val.length) (hg : group.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (hblk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
      (tAbs x).slot ≠ none → spaceAbs h.tables.length q y = y.val)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hinv : Formal.Cap.Inv P (absI kd base h.tables h.ipc h.clock))
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hsp : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val = group.val)
    (hlive : (absI kd base h.tables h.ipc h.clock).maskOf group.val ≠ none)
    (hlead : tid.val ≠ group.val →
      (absI kd base h.tables h.ipc h.clock).ipc.th group.val = .running ∧
      (absI kd base h.tables h.ipc h.clock).ipc.space group.val = group.val)
    (hown : ∀ u, (absI kd base h.tables h.ipc h.clock).ipc.space u = group.val →
      u = group.val ∨ u = tid.val)
    (hin : tid.val ≠ group.val → (absI kd base h.tables h.ipc h.clock).ipc.inbox group.val = none)
    (hstep : capabilities.core.member.leave h group key tid = ok (true, h')) :
    Formal.Cap.Step P (absI kd base h.tables h.ipc h.clock)
        (absI kd (leaveBase base tid.val) h'.tables h'.ipc h'.clock) ∨
      ∃ s, Steps P (absI kd base h.tables h.ipc h.clock) s ∧
        Formal.Cap.Step P s
          (absI kd (closeBase (leaveBase base tid.val) group.val) h'.tables h'.ipc h'.clock) := by
  rcases leave_any kd base h h' group key tid S ht hn hpast (replyPair_of_ipcInv J tid.val) true hstep with
    ⟨hb, -⟩ | ⟨v2, h1, w, i2, ea, er, a1, a2, e, ⟨hb, -⟩ | ⟨-, hclose⟩⟩
  · cases hb
  · cases hb
  -- The state close starts from, and its abstraction.
  generalize hsp' : i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE = sp at e hclose
  have hme : absI kd (leaveBase base tid.val) (lvHeld h1 w i2 sp).tables (lvHeld h1 w i2 sp).ipc
      (lvHeld h1 w i2 sp).clock = Formal.Cap.threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val := by
    simp only [lvHeld]; rw [a1, a2]; exact e
  -- The first step: the thread leaves.
  have step1 : Formal.Cap.Step P (absI kd base h.tables h.ipc h.clock)
      (Formal.Cap.threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val) := by
    by_cases hst : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val = tid.val
    · have htg : tid.val = group.val := by rw [← hst, hsp]
      exact Formal.Cap.Step.threadLeaveLeader _ _ hst (by rw [htg]; exact hlive)
    · exact Formal.Cap.Step.threadLeave _ _ hst
  -- Kernel facts where close starts.
  obtain ⟨-, -, -, a4, -, -, a7, -⟩ :=
    abandon_ok (memHeld h (h.members.set (UScalar.cast .Usize group) v2)) h1 tid S ht ea
  simp only [memHeld] at a4 a7
  have hth1 : tid.val < h1.ipc.th.val.length := by rw [a7, relTh_length]; exact ht
  obtain ⟨r1, r2, -, -, -, -⟩ := reset_ok2 h1.ipc tid i2 hth1 er
  have Sm : IpcShape (lvHeld h1 w i2 sp).ipc := by
    show IpcShape { i2 with space := sp }
    rw [← hsp']
    exact space_set_shape i2 (reset_shape h1.ipc i2 tid
      (abandon_shape (memHeld h (h.members.set (UScalar.cast .Usize group) v2)) h1 tid S ht ea) hth1 er) _ _
  have lth : (lvHeld h1 w i2 sp).ipc.th.val.length = h.ipc.th.val.length := by
    show i2.th.val.length = _; rw [r2, List.length_set, a7, relTh_length]
  have ltab : (lvHeld h1 w i2 sp).tables = h.tables := a1
  have hblk' : ∀ q x y, (lvHeld h1 w i2 sp).ipc.th.val[q]? = some x →
      (lvHeld h1 w i2 sp).ipc.space.val[q]? = some y → (tAbs x).slot ≠ none →
      spaceAbs (lvHeld h1 w i2 sp).tables.length q y = y.val := by
    intro q x y hx hy hs
    have hx' : i2.th.val[q]? = some x := hx
    have hy' : sp.val[q]? = some y := hy
    rw [ltab]
    by_cases hq : q = tid.val
    · subst hq
      rw [r2, List.getElem?_set_self hth1] at hx'
      injection hx' with hx'; subst hx'; exact absurd rfl hs
    · rw [r2, List.getElem?_set_ne (Ne.symm hq), a7] at hx'
      rw [← hsp', alloc.vec.Vec.set_val_eq, cast_u32_usize, List.getElem?_set_ne (Ne.symm hq), r1, a4] at hy'
      rcases relTh_get _ _ _ _ _ hx' with hr | hr
      · subst hr; exact absurd rfl hs
      · exact hblk q x y hr hy' hs
  -- Specification facts where close starts: those of threadLeavePost.
  have J' : Formal.Cap.IpcInv P (absI kd (leaveBase base tid.val) (lvHeld h1 w i2 sp).tables
      (lvHeld h1 w i2 sp).ipc (lvHeld h1 w i2 sp).clock) := by
    rw [hme]; exact Formal.Cap.ipcinv_step hinv J step1
  have hacts' : Formal.Cap.Acts (absI kd (leaveBase base tid.val) (lvHeld h1 w i2 sp).tables
      (lvHeld h1 w i2 sp).ipc (lvHeld h1 w i2 sp).clock) group.val := by
    rw [hme]
    refine ⟨hlive, group.val, ?_, ?_⟩
    · show (if group.val = tid.val ∨ _ then Formal.Cap.TState.running else _) = _
      by_cases htg : tid.val = group.val
      · rw [if_pos (Or.inl htg.symm)]
      · rw [(hlead htg).1]; split <;> rfl
    · show Formal.Cap.setF _ tid.val tid.val group.val = group.val
      unfold Formal.Cap.setF
      by_cases htg : tid.val = group.val
      · rw [if_pos htg.symm]; exact htg
      · rw [if_neg (Ne.symm htg)]; exact (hlead htg).2
  have hown' : ∀ u, (absI kd (leaveBase base tid.val) (lvHeld h1 w i2 sp).tables
      (lvHeld h1 w i2 sp).ipc (lvHeld h1 w i2 sp).clock).ipc.space u = group.val → u = group.val := by
    rw [hme]
    intro u hu
    change Formal.Cap.setF _ tid.val tid.val u = group.val at hu
    unfold Formal.Cap.setF at hu
    by_cases hut : u = tid.val
    · rw [if_pos hut] at hu; rw [hut]; exact hu
    · rw [if_neg hut] at hu
      rcases hown u hu with e | e
      · exact e
      · exact absurd e hut
  have hin' : (absI kd (leaveBase base tid.val) (lvHeld h1 w i2 sp).tables
      (lvHeld h1 w i2 sp).ipc (lvHeld h1 w i2 sp).clock).ipc.inbox group.val = none := by
    rw [hme]
    show Formal.Cap.setF _ tid.val none group.val = none
    unfold Formal.Cap.setF
    by_cases htg : tid.val = group.val
    · rw [if_pos htg.symm]
    · rw [if_neg (Ne.symm htg)]; exact hin htg
  have hpast' : ∀ q, (lvHeld h1 w i2 sp).ipc.th.length ≤ q →
      (leaveBase base tid.val).ipc.th q = .running ∧ (leaveBase base tid.val).ipc.replyTo q = none := by
    intro q hq
    exact hpast q (by show h.ipc.th.val.length ≤ q; rw [← lth]; exact hq)
  rcases close_refines P kd (leaveBase base tid.val) (lvHeld h1 w i2 sp) h' group key Sm
      (by rw [lth]; exact hL) (by rw [lth]; exact hg) (by rw [ltab]; exact hn) hpast' hblk'
      (by rw [ltab]; exact G) h64 (by show h1.clock.val + 4096 ≤ U64.max; rw [a2]; exact hclk)
      J' hacts' hown' hin' hclose with e' | ⟨s, hs, st⟩
  · left; rw [e', hme]; exact step1
  · right
    rw [hme] at hs
    exact ⟨s, Steps.trans (Steps.tail (Steps.refl _) step1) hs, st⟩

#print axioms leave_last_refines

end NonosExtraction.CapCoreView
