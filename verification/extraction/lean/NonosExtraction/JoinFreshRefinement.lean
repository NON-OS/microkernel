/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Freshness of a joining thread, read from the kernel state.** `Fresh` of
the specification asks that the thread names its own space and that no
process lives at its id. `fresh_absI` derives both from what `Held` holds:
no live table at the id (`Holds`, the read of `held::holds`) and a space
slot that is `NO_TABLE`, which `member::leave` and `life::close` write and
`Ipc::reach` fills new slots with (src/capabilities/core), or the id itself. `join_refines_held` is `join_refines` with `hfresh`
replaced by these two kernel facts.
-/
import NonosExtraction.PidFreshRefinement
import NonosExtraction.CapCoreMemberRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.JoinFresh
open NonosExtraction.CapCoreView NonosExtraction.PidFresh

/-- The space slot of `tid`, when the IPC state has one, is `NO_TABLE` or `tid`. -/
def SpaceIdle (ipc : Ipc) (tid : Std.U32) : Prop :=
  ∀ x, ipc.space.val[tid.val]? = some x →
    x = capabilities.core.ipc.types.NO_TABLE ∨ x = tid

theorem fresh_absI (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (h : Held)
    (tid : Std.U32) (S : IpcShape h.ipc)
    (hpast : ∀ p, h.ipc.th.length ≤ p →
      base.ipc.space p = spaceAbs h.tables.length p capabilities.core.ipc.types.NO_TABLE)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hfree : ¬ Holds h.tables tid) (hidle : SpaceIdle h.ipc tid) :
    Formal.Cap.Fresh (absI kd base h.tables h.ipc h.clock) tid.val := by
  refine ⟨?_, (maskOf_absI_none kd base h.tables h.ipc h.clock tid).2 hfree⟩
  have hsp : ∀ x : Std.U32, (x = capabilities.core.ipc.types.NO_TABLE ∨ x = tid) →
      spaceAbs h.tables.length tid.val x = tid.val := by
    rintro x (rfl | rfl)
    · unfold spaceAbs; rw [if_pos ⟨hn, rfl⟩]
    · unfold spaceAbs; split
      · next hc => rw [hc.2]
      · rfl
  show (ipcAbs base.ipc h.ipc h.tables.length).space tid.val = tid.val
  unfold ipcAbs; simp only
  cases e : h.ipc.space.val[tid.val]? with
  | some x => exact hsp x (hidle x e)
  | none =>
    have hl : h.ipc.th.length ≤ tid.val := by
      rw [S.space]; exact List.getElem?_eq_none_iff.mp e
    rw [hpast _ hl]; exact hsp _ (Or.inl rfl)

theorem join_refines_held (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc)
    (hpast : ∀ p, h.ipc.th.length ≤ p → base.ipc.th p = .running ∧
      base.ipc.space p = spaceAbs h.tables.length p capabilities.core.ipc.types.NO_TABLE ∧
      base.ipc.inbox p = none ∧ base.ipc.replyTo p = none)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hfree : ¬ Holds h.tables tid) (hidle : SpaceIdle h.ipc tid)
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) group.val)
    (hstep : capabilities.core.member.join h group key tid = ok h') :
    h' = h ∨ Formal.Cap.StepAs P (absI kd base h.tables h.ipc h.clock)
      (absI kd (joinBase base tid.val) h'.tables h'.ipc h'.clock)
      (.threadJoin group.val tid.val) :=
  join_refines P kd base h h' group key tid S hpast
    (fresh_absI kd base h tid S (fun p hp => (hpast p hp).2.1) hn hfree hidle) hacts hstep

end NonosExtraction.JoinFresh

#print axioms NonosExtraction.JoinFresh.fresh_absI
#print axioms NonosExtraction.JoinFresh.join_refines_held
