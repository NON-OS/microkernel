/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`cancel_gone` as the specification `cancelGone`.** `cgTh`, what the
kernel `cancel_gone` leaves of one thread (`cancel_gone_ok`), read through
`tAbs`, is the thread state `Formal.Cap.cancelGone` gives over the abstract
tables (`cgTh_abs`), for a thread whose table entry is a table index: a
blocked thread never sits on `NO_TABLE`, which `leave` and `close` write only
after they reset the thread to running. And under `Formal.Cap.IpcInv`, which
puts the slot of every blocked thread in the tables, cancelling against the state
itself changes nothing (`cancelGone_self`): the start of `close` Delete
loop satisfies its `Reached`.
-/

import NonosExtraction.CapCoreCancelGoneRefinement
import Formal.Cap.Ipc

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- **One thread through `cancel_gone`**: the kernel cancel of thread `q`,
    whose table entry `y` reads as itself, is that of the specification. -/
theorem cgTh_abs (kd : Std.U8 → Formal.Cap.Kind) (b : Formal.Cap.St) (t : Tables) (c : Std.U64)
    (sp : List Std.U32) (q : Nat) (x : TSt) (y : Std.U32) (hy : sp[q]? = some y)
    (I : Formal.Cap.Ipc) (hth : I.th q = tAbs x) (hsp : I.space q = y.val) :
    tAbs (cgTh t sp q x) = (Formal.Cap.cancelGone (abs kd b t c) I).th q := by
  unfold Formal.Cap.cancelGone
  simp only [hth, hsp]
  have key : ∀ h : Std.U32, ((abs kd b t c).lookup ⟨y.val, h.val⟩).isSome = true ↔
      cell t ⟨y, h⟩ ≠ none := by
    intro h
    rw [lookup_abs, show cellN t y.val h.val = cell t ⟨y, h⟩ from cellN_absSlot t ⟨y, h⟩]
    cases cell t ⟨y, h⟩ <;> simp
  cases x with
  | SendBlocked ep h bb m call =>
    simp only [cgTh, hy, Option.getD_some, tAbs, Formal.Cap.TState.slot]
    by_cases e : cell t ⟨y, h⟩ = none
    · have : ((abs kd b t c).lookup ⟨y.val, h.val⟩).isSome = false := by
        cases e' : ((abs kd b t c).lookup ⟨y.val, h.val⟩).isSome
        · rfl
        · exact absurd e ((key h).1 e')
      rw [if_pos e, this]; rfl
    · rw [if_neg e, if_pos ((key h).2 e)]
  | RecvBlocked ep h r =>
    simp only [cgTh, hy, Option.getD_some, tAbs, Formal.Cap.TState.slot]
    by_cases e : cell t ⟨y, h⟩ = none
    · have : ((abs kd b t c).lookup ⟨y.val, h.val⟩).isSome = false := by
        cases e' : ((abs kd b t c).lookup ⟨y.val, h.val⟩).isSome
        · rfl
        · exact absurd e ((key h).1 e')
      rw [if_pos e, this]; rfl
    · rw [if_neg e, if_pos ((key h).2 e)]
  | Running => rfl
  | ReplyWait s => rfl

/-- **Cancelling against the state itself changes nothing** under the IPC
    invariant: the slot of every blocked thread holds a capability. -/
theorem cancelGone_self {P : Formal.Cap.Plat} {s : Formal.Cap.St} (J : Formal.Cap.IpcInv P s) :
    Formal.Cap.cancelGone s s.ipc = s.ipc := by
  unfold Formal.Cap.cancelGone
  congr 1
  funext q
  cases e : s.ipc.th q with
  | sendBlocked ep h bb m call =>
    obtain ⟨k, hk, -⟩ := J.sendAuth q ep h bb m call e
    simp [Formal.Cap.TState.slot, hk]
  | recvBlocked ep h =>
    obtain ⟨k, hk, -⟩ := J.recvAuth q ep h e
    simp [Formal.Cap.TState.slot, hk]
  | running => rfl
  | replyWait s => rfl

theorem cgTh_unblocked {t : Tables} {sp : List Std.U32} {q : Nat} {x : TSt}
    (h : (tAbs x).slot = none) : cgTh t sp q x = x := by
  cases x <;> simp_all [tAbs, Formal.Cap.TState.slot, cgTh]

/-- **`cancel_gone` over the whole IPC state**: its result, read through
    `ipcAbs`, is `Formal.Cap.cancelGone` of the state it started from, for
    an IPC state whose blocked threads each act on a table index. Threads
    past the vectors of the kernel are running in the base. -/
theorem cancel_gone_abs (kd : Std.U8 → Formal.Cap.Kind) (b : Formal.Cap.St) (t : Tables)
    (c : Std.U64) (base : Formal.Cap.Ipc) (ipc ipc' : Ipc) (w : Std.Usize) (n : Nat)
    (S : IpcShape ipc) (hL : ipc.th.val.length ≤ 2 ^ 32)
    (hpast : ∀ q, ipc.th.length ≤ q → base.th q = .running)
    (hblk : ∀ q x y, ipc.th.val[q]? = some x → ipc.space.val[q]? = some y →
      (tAbs x).slot ≠ none → spaceAbs n q y = y.val)
    (e : capabilities.core.ipc.cancel.cancel_gone t ipc = ok (w, ipc')) :
    ipcAbs base ipc' n = Formal.Cap.cancelGone (abs kd b t c) (ipcAbs base ipc n) := by
  obtain ⟨hs, hi, hr, hlen, hth⟩ := cancel_gone_ok t ipc w ipc' hL e
  unfold ipcAbs
  rw [hs, hi, hr]
  unfold Formal.Cap.cancelGone
  congr 1
  funext q
  simp only
  rw [hth q]
  cases ex : ipc.th.val[q]? with
  | none =>
    have hq : ipc.th.length ≤ q := by
      have := List.getElem?_eq_none_iff.mp ex; simpa using this
    simp only [Option.map_none]
    rw [hpast q hq]; rfl
  | some x =>
    simp only [Option.map_some]
    have hql : q < ipc.space.val.length := by
      have h1 := (List.getElem?_eq_some_iff.mp ex).1
      have h2 : ipc.th.val.length = ipc.space.val.length := S.space
      rw [← h2]; exact h1
    obtain ⟨y, ey⟩ : ∃ y, ipc.space.val[q]? = some y := ⟨ipc.space.val[q], List.getElem?_eq_getElem hql⟩
    by_cases hb : (tAbs x).slot = none
    · rw [cgTh_unblocked hb]
      simp only [hb]
    · have := cgTh_abs kd b t c ipc.space.val q x y ey
        { base with
          th := fun p => match ipc.th.val[p]? with | some x => tAbs x | none => base.th p
          space := fun p => match ipc.space.val[p]? with | some x => spaceAbs n p x | none => base.space p
          inbox := fun p => match ipc.inbox.val[p]? with | some x => x.map dAbs | none => base.inbox p
          replyTo := fun p => match ipc.reply_to.val[p]? with
            | some x => x.map (·.val) | none => base.replyTo p }
        (by simp only [ex]) (by simp only [ey]; exact hblk q x y ex ey hb)
      rw [this]
      unfold Formal.Cap.cancelGone
      simp only [ex, ey]

#print axioms cgTh_abs
#print axioms cancelGone_self
#print axioms cancel_gone_abs

end NonosExtraction.CapCoreView
