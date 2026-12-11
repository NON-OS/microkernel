/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**`cancel_gone` keeps `IpcShape` (F-6).** The wake of the waiters of every
emptied slot unlinks each cancelled thread from its queue (`unlink_shape`)
and sets it running; the per-thread vectors keep their lengths and every
queue head, tail, link and owed reply still names a thread. `shape_th`: a
change of thread states alone, at the same length, keeps `IpcShape`.
-/

import NonosExtraction.CapCoreUnlinkShapeRefinement
import NonosExtraction.CapCoreCancelGoneRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false
set_option linter.unusedSimpArgs false
namespace NonosExtraction.CapCoreView

theorem shape_th {ipc : Ipc} (S : IpcShape ipc) (v : alloc.vec.Vec TSt)
    (hv : v.length = ipc.th.length) : IpcShape { ipc with th := v } where
  space := by show v.length = _; rw [hv]; exact S.space
  inbox := by show v.length = _; rw [hv]; exact S.inbox
  reply := by show v.length = _; rw [hv]; exact S.reply
  qheads := fun i q h x hx => by show x.val < v.length; rw [hv]; exact S.qheads i q h x hx
  owed := fun p q h => by show q.val < v.length; rw [hv]; exact S.owed p q h
  next := by show v.length = _; rw [hv]; exact S.next
  qtails := fun i q h x hx => by show x.val < v.length; rw [hv]; exact S.qtails i q h x hx
  links := fun p x h => by show x.val < v.length; rw [hv]; exact S.links p x h

/-- The result of the loop, as the IPC state `cancel_gone` returns. -/
def cgIpc (y : CgOut) : Ipc :=
  { th := y.1, space := y.2.1, next := y.2.2.1, queues := y.2.2.2.1, inbox := y.2.2.2.2.1,
    reply_to := y.2.2.2.2.2.1 }

theorem cancel_shape_body (tables : Tables) :
    ∀ x : Ipc × Std.Usize × Std.Usize, IpcShape x.1 → ∀ r,
      capabilities.core.ipc.cancel.cancel_gone_loop.body tables x.1 x.2.1 x.2.2 = ok r →
      match r with
      | .done y => IpcShape (cgIpc y)
      | .cont x' => IpcShape x'.1 ∧ x'.1.th.val.length - x'.2.2.val <
          x.1.th.val.length - x.2.2.val := by
  rintro ⟨i1, w, p⟩ S r e
  simp only at S
  unfold capabilities.core.ipc.cancel.cancel_gone_loop.body at e
  simp only [bind_tc_ok] at e
  split at e
  swap
  · injection e with e; subst e; exact S
  rename_i hlt
  have hpl : p.val < i1.th.val.length := by scalar_tac
  obtain ⟨t, et, e⟩ := bind_ok_inv e
  obtain ⟨th', eth, e⟩ := bind_ok_inv e
  obtain ⟨tup, etup, e⟩ := bind_ok_inv e
  have hkey : IpcShape (cgIpc tup) ∧ tup.1.val.length = i1.th.val.length := by
    cases th' with
    | none => injection etup with etup; subst etup; exact ⟨S, rfl⟩
    | some pr =>
      obtain ⟨ep, h⟩ := pr
      simp only [lift, bind_tc_ok] at etup
      obtain ⟨i2, _, etup⟩ := bind_ok_inv etup
      split at etup
      · obtain ⟨ipc1, eu, etup⟩ := bind_ok_inv etup
        obtain ⟨⟨y1, f1⟩, em, etup⟩ := bind_ok_inv etup
        obtain ⟨w2, _, etup⟩ := bind_ok_inv etup
        injection etup with etup; subst etup
        obtain ⟨S1, _⟩ := unlink_shape _ _ _ _ S eu
        obtain ⟨k1, _, _, _⟩ := unlink_keeps _ _ _ _ eu
        rw [(imu_ok_inv em).2]
        have hl : (alloc.vec.Vec.set ipc1.th p
            capabilities.core.ipc.types.TState.Running).length = ipc1.th.length := by
          simp [alloc.vec.Vec.set]
        exact ⟨shape_th S1 _ hl, by simp [alloc.vec.Vec.set, k1]⟩
      · injection etup with etup; subst etup; exact ⟨S, rfl⟩
  rcases tup with ⟨v, v1, v2, v3, v4, v5, woken1⟩
  obtain ⟨p1, ep1, e⟩ := bind_ok_inv e
  have hp1 : p1.val = p.val + 1 := by
    have := UScalar.add_equiv p 1#usize
    rw [ep1] at this; rw [this.2.1]; rfl
  injection e with e; subst e
  simp only [cgIpc] at hkey
  exact ⟨hkey.1, by simp only; rw [hkey.2]; omega⟩

/-- **`cancel_gone` keeps `IpcShape`.** -/
theorem cancel_gone_shape (tables : Tables) (ipc : Ipc) (w : Std.Usize) (ipc' : Ipc)
    (S : IpcShape ipc) (e : capabilities.core.ipc.cancel.cancel_gone tables ipc = ok (w, ipc')) :
    IpcShape ipc' := by
  unfold capabilities.core.ipc.cancel.cancel_gone at e
  obtain ⟨y, ey, e⟩ := bind_ok_inv e
  have hy : IpcShape (cgIpc y) := by
    unfold capabilities.core.ipc.cancel.cancel_gone_loop at ey
    exact loop_ok_ind _ (fun x => IpcShape x.1) (fun y => IpcShape (cgIpc y))
      (fun st => st.1.th.val.length - st.2.2.val)
      (fun x hx r er => by
        have := cancel_shape_body tables x hx r er
        cases r <;> exact this) (ipc, 0#usize, 0#usize) y S ey
  rcases y with ⟨v, v1, v2, v3, v4, v5, woken⟩
  injection e with e; injection e with _ e; subst e
  exact hy

#print axioms cancel_gone_shape

end NonosExtraction.CapCoreView
