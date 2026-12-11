/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`ipc::unlink` keeps `IpcShape`.** `unlink` walks the queue of an endpoint by
its links to the thread it removes; a queue with a cycle would walk forever,
so the loop has no measure that falls. `loop_partial` is partial
correctness by fixpoint induction instead: what a loop that returned
returns satisfies what every turn guarantees. Every value `unlink` writes
(a successor link, the node before, or none) names a thread, so the queues
and links still do (`unlink_shape`).
-/

import NonosExtraction.CapCoreLeaveRefinement
import NonosExtraction.CapCoreIpcShapeRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- **Partial correctness of a loop that returned**, with no measure: a
    property every turn keeps holds of the result. -/
theorem loop_partial {α β : Type} (body : α → Result (ControlFlow α β)) (inv : α → Prop)
    (post : β → Prop)
    (hb : ∀ x, inv x → ∀ r, body x = ok r →
      match r with | .done y => post y | .cont x' => inv x') :
    ∀ x y, inv x → loop body x = ok y → post y := by
  have key : ∀ x, inv x → ∀ y, loop body x = ok y → post y := by
    refine loop.fixpoint_induct body (fun f => ∀ x, inv x → ∀ y, f x = ok y → post y) ?_ ?_
    · apply Lean.Order.admissible_pi_apply (P := fun x r => inv x → ∀ y, r = ok y → post y)
      intro x
      exact Lean.Order.admissible_flatOrder (b := Result.div) _ (by intro _ y h; cases h)
    · intro f ih x hx y e
      simp only at e
      cases eb : body x with
      | ok r =>
        rw [eb] at e
        have := hb x hx r eb
        cases r with
        | cont x' => exact ih x' this y e
        | done z => simp only at e; cases e; exact this
      | fail _ => rw [eb] at e; cases e
      | div => rw [eb] at e; cases e
  intro x y hx e; exact key x hx y e

theorem iu_ok_inv {α : Type} {v : alloc.vec.Vec α} {i : Std.Usize} {y : α}
    (h : alloc.vec.Vec.index_usize v i = ok y) : ∃ hi : i.val < v.val.length, y = v.val[i.val] := by
  unfold alloc.vec.Vec.index_usize at h
  split at h
  · cases h
  · rename_i x hx
    obtain ⟨hl, hx'⟩ := List.getElem?_eq_some_iff.mp hx
    injection h with h; subst h
    exact ⟨hl, hx'.symm⟩

/-- Every link names a thread. -/
def LinksIn (nx : alloc.vec.Vec (Option Std.U32)) (n : Nat) : Prop :=
  ∀ (p : Nat) (x : Std.U32), nx.val[p]? = some (some x) → x.val < n

/-- Every queue head and tail names a thread. -/
def QsIn (qs : alloc.vec.Vec Queue) (n : Nat) : Prop :=
  ∀ (i : Nat) (q : Queue), qs.val[i]? = some q →
    (∀ x, q.head = some x → x.val < n) ∧ (∀ x, q.tail = some x → x.val < n)

/-- The state of the unlink loop: the node it stands on and the one before it
    name threads. -/
def UlInv (n : Nat) (st : Option Std.U32 × Option Std.U32) : Prop :=
  (∀ x, st.1 = some x → x.val < n) ∧ (∀ x, st.2 = some x → x.val < n)

/-- What the unlink loop returns: links and queues of the same lengths, all
    naming threads. -/
def UlPost (nx0 : alloc.vec.Vec (Option Std.U32)) (qs0 : alloc.vec.Vec Queue) (n : Nat)
    (res : alloc.vec.Vec (Option Std.U32) × alloc.vec.Vec Queue) : Prop :=
  res.1.val.length = nx0.val.length ∧ res.2.val.length = qs0.val.length ∧
    LinksIn res.1 n ∧ QsIn res.2 n

theorem linksIn_set {v : alloc.vec.Vec (Option Std.U32)} {n : Nat} (L : LinksIn v n)
    (i : Std.Usize) (y : Option Std.U32) (hy : ∀ z, y = some z → z.val < n) :
    LinksIn (v.set i y) n := by
  intro q z hz
  rw [alloc.vec.Vec.set_val_eq, List.getElem?_set] at hz
  split at hz
  · split at hz
    · injection hz with hz; exact hy z hz
    · cases hz
  · exact L q z hz

theorem qsIn_set {v : alloc.vec.Vec Queue} {n : Nat} (Q : QsIn v n) (i : Std.Usize) (y : Queue)
    (hh : ∀ z, y.head = some z → z.val < n) (ht : ∀ z, y.tail = some z → z.val < n) :
    QsIn (v.set i y) n := by
  intro k q hq
  rw [alloc.vec.Vec.set_val_eq, List.getElem?_set] at hq
  split at hq
  · split at hq
    · injection hq with hq; subst hq; exact ⟨hh, ht⟩
    · cases hq
  · exact Q k q hq

theorem qsIn_get {v : alloc.vec.Vec Queue} {n : Nat} (Q : QsIn v n) {i : Nat} (hi : i < v.val.length) :
    (∀ z, (v.val[i]).head = some z → z.val < n) ∧ (∀ z, (v.val[i]).tail = some z → z.val < n) :=
  Q i _ (List.getElem?_eq_getElem hi)

theorem unlink_body (nx : alloc.vec.Vec (Option Std.U32)) (qs : alloc.vec.Vec Queue) (n : Nat)
    (hl : nx.val.length = n) (L : LinksIn nx n) (Q : QsIn qs n) (ep : Std.U64) (p : Std.U32)
    (st : Option Std.U32 × Option Std.U32) (hi : UlInv n st) (r)
    (e : capabilities.core.ipc.cancel.unlink_loop.body nx qs ep p st.1 st.2 = ok r) :
    match r with | .done y => UlPost nx qs n y | .cont st' => UlInv n st' := by
  obtain ⟨at1, prev⟩ := st
  obtain ⟨ha, hp⟩ := hi
  simp only at ha hp e
  unfold capabilities.core.ipc.cancel.unlink_loop.body at e
  cases at1 with
  | none =>
    simp only at e; injection e with e; subst e
    exact ⟨rfl, rfl, L, Q⟩
  | some x =>
    have hx : x.val < n := ha x rfl
    simp only at e
    split at e
    · simp only [lift, bind_tc_ok, alloc.vec.Vec.index_slice_index] at e
      obtain ⟨after, ea, e⟩ := bind_ok_inv e
      obtain ⟨hia, hae⟩ := iu_ok_inv ea
      have hA : ∀ z, after = some z → z.val < n :=
        fun z hz => L _ z (by rw [List.getElem?_eq_getElem hia, ← hae, hz])
      obtain ⟨⟨v2, v3⟩, e23, e⟩ := bind_ok_inv e
      -- what the first write leaves
      have h23 : v2.val.length = nx.val.length ∧ v3.val.length = qs.val.length ∧
          LinksIn v2 n ∧ QsIn v3 n := by
        cases prev with
        | none =>
          simp only [ix_spec, bind_tc_ok, alloc.vec.Vec.index_mut_slice_index] at e23
          obtain ⟨⟨q, f⟩, eq, e23⟩ := bind_ok_inv e23
          obtain ⟨hq, rfl⟩ := imu_ok_inv eq
          rw [imu_val _ _ hq] at eq; injection eq with eq; injection eq with eq; subst eq
          injection e23 with e23; injection e23 with e2 e3; subst e2 e3
          refine ⟨rfl, by simp, L, qsIn_set Q _ _ hA (qsIn_get Q hq).2⟩
        | some b =>
          simp only [alloc.vec.Vec.index_mut_slice_index] at e23
          obtain ⟨⟨_, f⟩, eq, e23⟩ := bind_ok_inv e23
          obtain ⟨_, rfl⟩ := imu_ok_inv eq
          injection e23 with e23; injection e23 with e2 e3; subst e2 e3
          exact ⟨by simp, rfl, linksIn_set L _ _ hA, Q⟩
      obtain ⟨l2, l3, L2, Q3⟩ := h23
      simp only [ix_spec, bind_tc_ok] at e
      obtain ⟨q, eq, e⟩ := bind_ok_inv e
      obtain ⟨_, rfl⟩ := iu_ok_inv eq
      obtain ⟨bb, _, e⟩ := bind_ok_inv e
      obtain ⟨v4, e4, e⟩ := bind_ok_inv e
      have h4 : v4.val.length = qs.val.length ∧ QsIn v4 n := by
        split at e4
        · simp only [alloc.vec.Vec.index_mut_slice_index] at e4
          obtain ⟨⟨q1, f⟩, eq1, e4⟩ := bind_ok_inv e4
          obtain ⟨hq1, rfl⟩ := imu_ok_inv eq1
          rw [imu_val _ _ hq1] at eq1; injection eq1 with eq1; injection eq1 with eq1; subst eq1
          injection e4 with e4; subst e4
          exact ⟨by simp [l3], qsIn_set Q3 _ _ (qsIn_get Q3 hq1).1 hp⟩
        · injection e4 with e4; subst e4; exact ⟨l3, Q3⟩
      simp only [lift, bind_tc_ok, alloc.vec.Vec.index_mut_slice_index] at e
      obtain ⟨⟨_, f⟩, ef, e⟩ := bind_ok_inv e
      obtain ⟨_, rfl⟩ := imu_ok_inv ef
      injection e with e; subst e
      exact ⟨by simp [l2], h4.1, linksIn_set L2 _ _ (by intro z hz; cases hz), h4.2⟩
    · simp only [lift, bind_tc_ok, alloc.vec.Vec.index_slice_index] at e
      obtain ⟨y, ey, e⟩ := bind_ok_inv e
      obtain ⟨hy, hye⟩ := iu_ok_inv ey
      have e' : ok (cont (y, some x)) = ok r := e
      have e'' := (Result.ok.inj e').symm; subst e''
      refine ⟨fun z hz => L _ z (by simp only at hz; rw [List.getElem?_eq_getElem hy, ← hye, hz]),
        fun z hz => ?_⟩
      simp only at hz; cases hz; exact hx

/-- **`unlink` keeps `IpcShape`**, and changes nothing but the queues and
    their links. -/
theorem unlink_shape (ipc r : Ipc) (ep : Std.U64) (p : Std.U32) (S : IpcShape ipc)
    (e : capabilities.core.ipc.cancel.unlink ipc ep p = ok r) : IpcShape r ∧ QOnly ipc r := by
  have hl : ipc.next.val.length = ipc.th.length := S.next.symm
  have L : LinksIn ipc.next ipc.th.length := S.links
  have Q : QsIn ipc.queues ipc.th.length := fun i q hq => ⟨S.qheads i q hq, S.qtails i q hq⟩
  unfold capabilities.core.ipc.cancel.unlink at e
  rw [ix_spec] at e
  simp only [bind_tc_ok] at e
  split at e
  · injection e with e; subst e
    exact ⟨S, ⟨rfl, rfl, rfl, rfl, rfl, rfl⟩⟩
  · simp only [alloc.vec.Vec.index_slice_index] at e
    obtain ⟨q, eq, e⟩ := bind_ok_inv e
    obtain ⟨hq, hqe⟩ := iu_ok_inv eq
    obtain ⟨⟨v, v1⟩, el, e⟩ := bind_ok_inv e
    injection e with e; subst e
    unfold capabilities.core.ipc.cancel.unlink_loop at el
    have post := loop_partial _ (UlInv ipc.th.length) (UlPost ipc.next ipc.queues ipc.th.length)
      (fun st hst r er => by
        have := unlink_body ipc.next ipc.queues ipc.th.length hl L Q ep p st hst r er
        cases r <;> exact this)
      (q.head, none) (v, v1)
      ⟨fun x hx => by
          simp only at hx
          exact S.qheads _ q (by rw [List.getElem?_eq_getElem hq, ← hqe]) x hx,
        fun x hx => by cases hx⟩ el
    obtain ⟨l1, l2, L', Q'⟩ := post
    simp only at l1 l2 L' Q'
    have QO : QOnly ipc { ipc with next := v, queues := v1 } := ⟨rfl, rfl, rfl, rfl, l1, l2⟩
    exact ⟨shape_of S QO (fun i q' hq' => Q' i q' hq') (fun p' x hx => L' p' x hx), QO⟩

theorem relTh_length (th : List TSt) (o : Option (Option Std.U32)) (t : Nat) :
    (relTh th o t).length = th.length := by
  unfold relTh; split <;> simp

/-- **`abandon` keeps `IpcShape`**: it resets the entries of the leaving thread and those of the caller it owed, and unlinks it from the queue it
    was blocked on. -/
theorem abandon_shape (h h1 : Held) (tid : Std.U32) (S : IpcShape h.ipc)
    (ht : tid.val < h.ipc.th.val.length)
    (e : capabilities.core.outcome.abandon h tid = ok h1) : IpcShape h1.ipc := by
  obtain ⟨-, -, -, a4, a5, a6, a7, a8⟩ := abandon_ok h h1 tid S ht e
  have lth : h1.ipc.th.val.length = h.ipc.th.val.length := by rw [a7, relTh_length]
  -- the queue half, from h or from the unlink
  have qs : h1.ipc.th.length = h1.ipc.next.length ∧
      (∀ (i : Nat) (q : Queue), h1.ipc.queues.val[i]? = some q →
        ∀ x, q.head = some x → x.val < h1.ipc.th.length) ∧
      (∀ (i : Nat) (q : Queue), h1.ipc.queues.val[i]? = some q →
        ∀ x, q.tail = some x → x.val < h1.ipc.th.length) ∧
      (∀ (p : Nat) (x : Std.U32), h1.ipc.next.val[p]? = some (some x) →
        x.val < h1.ipc.th.length) := by
    have lt : h1.ipc.th.length = h.ipc.th.length := lth
    rcases a8 with ⟨n1, q1⟩ | ⟨ep, u, eu, n1, q1⟩
    · rw [lt, n1, q1]; exact ⟨S.next, S.qheads, S.qtails, S.links⟩
    · obtain ⟨Su, Qu⟩ := unlink_shape h.ipc u ep tid S eu
      have ut : u.th.length = h.ipc.th.length := by rw [Qu.th]
      rw [lt, n1, q1, ← ut]; exact ⟨Su.next, Su.qheads, Su.qtails, Su.links⟩
  obtain ⟨qn, qh, qt, ql⟩ := qs
  exact {
    space := by
      show h1.ipc.th.val.length = h1.ipc.space.val.length
      rw [lth, a4]; exact S.space
    inbox := by
      show h1.ipc.th.val.length = h1.ipc.inbox.val.length
      rw [lth, a5, List.length_set]; exact S.inbox
    reply := by
      show h1.ipc.th.val.length = h1.ipc.reply_to.val.length
      rw [lth, a6, List.length_set, clr_length]; exact S.reply
    qheads := qh
    owed := fun p x hx => by
      rw [a6, List.getElem?_set] at hx
      show x.val < h1.ipc.th.val.length
      rw [lth]
      split at hx
      · split at hx <;> cases hx
      · exact S.owed p x (clr_get _ _ _ _ _ _ hx)
    next := qn
    qtails := qt
    links := ql }

#print axioms loop_partial
#print axioms unlink_shape
#print axioms abandon_shape

end NonosExtraction.CapCoreView
