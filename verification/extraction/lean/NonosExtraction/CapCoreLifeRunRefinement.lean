/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**`life::run` refines the specification (E4).** A table call through
`life::run`, the IPC state included: from a `Good` state, a call that
returns `Ok` is one `Formal.Cap.Step` of `absI` with the label `actOf` (`StepAs`),
Revoke, Move and Delete with the waiters of every emptied slot woken
(`step_exact`, then `cancel_gone_abs`); a refused call leaves `Held` as it was.
The IPC premises are those of `cancel_gone_abs`, over the state before the call.
-/

import NonosExtraction.CapCoreRunRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The tables of `h`, as the step of the core reads them. -/
def tabs (h : capabilities.core.life.Held) : Tables := alloc.vec.Vec.deref h.tables

theorem spec_of {α : Type} {m : Result α} {Q : α → Prop} {x : α} (hs : m ⦃ Q ⦄) (e : m = ok x) :
    Q x := by
  rw [e] at hs; simpa using hs

/-- **E4: `life::run` refines the specification.** -/
theorem run_refines (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize)
    (call : capabilities.core.types.Call)
    (res : core.result.Result Unit capabilities.core.waits.Refused) (h' : capabilities.core.life.Held)
    (G : Good P kd (tabs h)) (h64 : System.Platform.numBits = 64)
    (hslots : P.slots = 4096) (hkd : KindsNamed kd)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (S : IpcShape h.ipc) (hL : h.ipc.th.val.length ≤ 2 ^ 32)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running)
    (hblk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
      (tAbs x).slot ≠ none → spaceAbs (tabs h).length q y = y.val)
    (e : capabilities.core.life.run h pid key call = ok (res, h')) :
    (res = .Ok () → Formal.Cap.StepAs P (absI kd base (tabs h) h.ipc h.clock)
      (absI kd base (tabs h') h'.ipc h'.clock) (actOf pid call)) ∧
    (res ≠ .Ok () → h' = h) := by
  let base' : Formal.Cap.St := { base with ipc := ipcAbs base.ipc h.ipc (tabs h).length }
  have hA : absI kd base (tabs h) h.ipc h.clock = abs kd base' (tabs h) h.clock := rfl
  unfold capabilities.core.life.run at e
  cases ho : capabilities.core.life.Held.owned h pid key with
  | fail _ => rw [ho] at e; cases e
  | div => rw [ho] at e; cases e
  | ok b =>
    rw [ho] at e
    simp only [bind_tc_ok] at e
    cases b with
    | false =>
      simp only [Bool.false_eq_true, if_false] at e
      cases e
      exact ⟨fun hr => (by cases hr), fun _ => rfl⟩
    | true =>
      simp only [if_true, lift, bind_tc_ok, alloc.vec.Vec.deref_mut] at e
      have hstep := spec_and
        (step_exact P kd base' (tabs h) h.clock pid call hslots G.rows G.classes hkd
          G.inv.idx G.inv.parAddr G.inv.cover (G.fits h64) (by rw [← hA]; exact hacts))
        (step_inv (tabs h) h.clock pid call G.inv (G.fits h64))
      cases hs : capabilities.core.step.step (tabs h) h.clock pid call with
      | fail _ =>
        have : capabilities.core.step.step h.tables h.clock pid call =
          fail _ := hs
        simp [this] at e
      | div =>
        have : capabilities.core.step.step h.tables h.clock pid call =
          div := hs
        simp [this] at e
      | ok r =>
        obtain ⟨r1, s1, i⟩ := r
        have hs' : capabilities.core.step.step h.tables h.clock pid call =
          ok (r1, s1, i) := hs
        simp [hs'] at e
        obtain ⟨⟨hok, herr⟩, _, hshape, _⟩ := spec_of hstep hs
        have hlen : s1.length = (tabs h).length := hshape.1
        have hl' : Slice.length (alloc.vec.Vec.deref s1) = Slice.length (tabs h) := hlen
        cases r1 with
        | Err er =>
          have hp := herr (by simp)
          simp only [Prod.mk.injEq] at hp
          obtain ⟨hs1, hi⟩ := hp
          simp only at e
          cases e
          refine ⟨fun hr => (by cases hr), fun _ => ?_⟩
          subst hi
          have : s1 = h.tables := hs1
          subst this
          rfl
        | Ok u =>
          have hst := hok rfl
          rw [← hA] at hst
          have done : ∀ J : Ipc,
              ipcAbs base.ipc J (Slice.length (alloc.vec.Vec.deref s1)) =
                (postOf call (abs kd base' (tabs h) h.clock) (abs kd base' s1 i)).ipc →
              Formal.Cap.StepAs P (absI kd base (tabs h) h.ipc h.clock)
                (absI kd base (alloc.vec.Vec.deref s1) J i) (actOf pid call) := by
            intro J hJ
            have eq : absI kd base (alloc.vec.Vec.deref s1) J i =
                postOf call (abs kd base' (tabs h) h.clock) (abs kd base' s1 i) := by
              unfold absI; rw [hJ]; try (cases call <;> rfl)
            rw [eq]; exact hst
          cases call with
          | Copy hs hd rights =>
            simp only [capabilities.core.life.empties, bind_tc_ok, Bool.false_eq_true, if_false] at e
            cases e
            exact ⟨fun _ => done h.ipc (by rw [hl']; rfl), fun hr => absurd rfl hr⟩
          | Mint hs hd rights b =>
            simp only [capabilities.core.life.empties, bind_tc_ok, Bool.false_eq_true, if_false] at e
            cases e
            exact ⟨fun _ => done h.ipc (by rw [hl']; rfl), fun hr => absurd rfl hr⟩
          | Move hs hd =>
            simp only [capabilities.core.life.empties, bind_tc_ok, if_true] at e
            cases hc : capabilities.core.ipc.cancel.cancel_gone (alloc.vec.Vec.deref s1) h.ipc with
            | fail _ => simp [hc] at e
            | div => simp [hc] at e
            | ok wi =>
              obtain ⟨w, i1⟩ := wi
              simp [hc] at e
              obtain ⟨rfl, rfl⟩ := e
              have cg := cancel_gone_abs kd base' (alloc.vec.Vec.deref s1) i base.ipc h.ipc i1 w
                (Slice.length (tabs h)) S hL hpast hblk hc
              exact ⟨fun _ => done i1 (by rw [hl', cg]; rfl), fun hr => absurd rfl hr⟩
          | Delete hd =>
            simp only [capabilities.core.life.empties, bind_tc_ok, if_true] at e
            cases hc : capabilities.core.ipc.cancel.cancel_gone (alloc.vec.Vec.deref s1) h.ipc with
            | fail _ => simp [hc] at e
            | div => simp [hc] at e
            | ok wi =>
              obtain ⟨w, i1⟩ := wi
              simp [hc] at e
              obtain ⟨rfl, rfl⟩ := e
              have cg := cancel_gone_abs kd base' (alloc.vec.Vec.deref s1) i base.ipc h.ipc i1 w
                (Slice.length (tabs h)) S hL hpast hblk hc
              exact ⟨fun _ => done i1 (by rw [hl', cg]; rfl), fun hr => absurd rfl hr⟩
          | Revoke hd =>
            simp only [capabilities.core.life.empties, bind_tc_ok, if_true] at e
            cases hc : capabilities.core.ipc.cancel.cancel_gone (alloc.vec.Vec.deref s1) h.ipc with
            | fail _ => simp [hc] at e
            | div => simp [hc] at e
            | ok wi =>
              obtain ⟨w, i1⟩ := wi
              simp [hc] at e
              obtain ⟨rfl, rfl⟩ := e
              have cg := cancel_gone_abs kd base' (alloc.vec.Vec.deref s1) i base.ipc h.ipc i1 w
                (Slice.length (tabs h)) S hL hpast hblk hc
              exact ⟨fun _ => done i1 (by rw [hl', cg]; rfl), fun hr => absurd rfl hr⟩

#print axioms run_refines

end NonosExtraction.CapCoreView
