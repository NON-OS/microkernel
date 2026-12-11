/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**`life::run` leaves a state fit for the next call (F-6).** `Ready` collects
the premises `run_refines` puts on the kernel state: `Good` tables, the IPC
vectors in shape, at most 2^32 threads, the ghost base running past the
vectors with no table, inbox or owed reply, a table count below
`NO_TABLE`, and every blocked thread acting on a table that exists.
`run_ready`: every call of `life::run` that returns, with any answer, leaves
a `Ready` state. The core step keeps `Good` (`step_good`) and the number of
tables; the wake of the emptied slots keeps the shape (`cancel_gone_shape`)
and leaves every thread it does not wake as it was (`cancel_gone_ok`).
-/

import NonosExtraction.CapCoreLifeRunRefinement
import NonosExtraction.CancelShapeRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- What `run_refines` needs of the tables and the IPC state. -/
structure Ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (t : Tables) (ipc : Ipc) : Prop where
  good : Good P kd t
  shape : IpcShape ipc
  len : ipc.th.val.length ≤ 2 ^ 32
  past : ∀ q, ipc.th.length ≤ q → base.ipc.th q = .running
  rest : ∀ q, ipc.th.length ≤ q →
    base.ipc.space q = spaceAbs t.length q capabilities.core.ipc.types.NO_TABLE ∧
    base.ipc.inbox q = none ∧ base.ipc.replyTo q = none
  room : t.length ≤ capabilities.core.ipc.types.NO_TABLE.val
  blk : ∀ q x y, ipc.th.val[q]? = some x → ipc.space.val[q]? = some y →
    (tAbs x).slot ≠ none → spaceAbs t.length q y = y.val

theorem cgTh_blocked (t : Tables) (sp : List Std.U32) (q : Nat) (x : TSt)
    (h : (tAbs (cgTh t sp q x)).slot ≠ none) : cgTh t sp q x = x := by
  cases x <;> simp only [cgTh] at h ⊢ <;> split <;>
    first | rfl | (rename_i hn; simp [hn, tAbs, Formal.Cap.TState.slot] at h)

/-- New tables of the same number, and the same IPC state or the one
    `cancel_gone` returns over them, are `Ready`. -/
theorem ready_next {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} {base : Formal.Cap.St}
    {t s1 : Tables} {ipc J : Ipc} (R : Ready P kd base t ipc) (G1 : Good P kd s1)
    (hlen : s1.length = t.length)
    (hJ : J = ipc ∨ ∃ w, capabilities.core.ipc.cancel.cancel_gone s1 ipc = ok (w, J)) :
    Ready P kd base s1 J := by
  rcases hJ with rfl | ⟨w, e⟩
  · exact ⟨G1, R.shape, R.len, R.past, fun q hq => by rw [hlen]; exact R.rest q hq,
      by rw [hlen]; exact R.room, fun q x y a b c => by rw [hlen]; exact R.blk q x y a b c⟩
  · obtain ⟨hs, _, _, hl, hth⟩ := cancel_gone_ok s1 ipc w J R.len e
    have hl' : J.th.length = ipc.th.length := hl
    refine ⟨G1, cancel_gone_shape s1 ipc w J R.shape e, by rw [hl]; exact R.len,
      fun q hq => R.past q (by rw [← hl']; exact hq),
      fun q hq => by rw [hlen]; exact R.rest q (by rw [← hl']; exact hq),
      by rw [hlen]; exact R.room, fun q x y a b c => ?_⟩
    rw [hth q] at a
    cases e0 : ipc.th.val[q]? with
    | none => rw [e0] at a; cases a
    | some x0 =>
      rw [e0] at a
      simp only [Option.map_some, Option.some.injEq] at a
      subst a
      rw [cgTh_blocked s1 ipc.space.val q x0 c] at c
      rw [hlen]; exact R.blk q x0 y e0 (by rw [← hs]; exact b) c

/-- **Every `life::run` that returns leaves a `Ready` state.** -/
theorem run_ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize)
    (call : capabilities.core.types.Call)
    (res : core.result.Result Unit capabilities.core.waits.Refused)
    (h' : capabilities.core.life.Held) (h64 : System.Platform.numBits = 64)
    (R : Ready P kd base (tabs h) h.ipc)
    (e : capabilities.core.life.run h pid key call = ok (res, h')) :
    Ready P kd base (tabs h') h'.ipc := by
  unfold capabilities.core.life.run at e
  obtain ⟨b, _, e⟩ := bind_ok_inv e
  cases b with
  | false => simp only [Bool.false_eq_true, if_false] at e; cases e; exact R
  | true =>
    simp only [if_true, lift, bind_tc_ok, alloc.vec.Vec.deref_mut] at e
    obtain ⟨⟨r1, s1, i⟩, hs, e⟩ := bind_ok_inv e
    obtain ⟨G1, _, hshape, _⟩ := spec_of (spec_and (step_good P kd (tabs h) h.clock pid call
      R.good h64) (step_inv (tabs h) h.clock pid call R.good.inv (R.good.fits h64))) hs
    have hlen : s1.length = (tabs h).length := hshape.1
    cases r1 with
    | Err er => simp only at e; cases e; exact ready_next R G1 hlen (Or.inl rfl)
    | Ok u =>
      simp only at e
      obtain ⟨b1, _, e⟩ := bind_ok_inv e
      cases b1 with
      | false =>
        simp only [Bool.false_eq_true, if_false] at e; cases e
        exact ready_next R G1 hlen (Or.inl rfl)
      | true =>
        simp only [if_true] at e
        obtain ⟨⟨w, i1⟩, hc, e⟩ := bind_ok_inv e
        cases e
        exact ready_next R G1 hlen (Or.inr ⟨w, hc⟩)

#print axioms run_ready

end NonosExtraction.CapCoreView
