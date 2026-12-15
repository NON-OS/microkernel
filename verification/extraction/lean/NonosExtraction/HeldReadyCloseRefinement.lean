/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Close, leave and `make` keep `MakeReady`** (F-6, F-7). `close_ready`,
`leave_ready` and `leave_last_ready`: under the premises of their `Len`
theorems, close, a leave and the last leave keep `MakeReady` in the base
their refinements end in (`closeBase`, `leaveBase`, and `closeBase` of
`leaveBase`). `make_ready`: from `MakeReady` and the premises of the
call, `make` returns, meets `MakePost` and leaves `MakeReady` in
`madeBase` for the pairs handed out after it. With
`HeldReadyRefinement.lean`, every writer of `Held` keeps the state
premises of `make`.
-/
import NonosExtraction.HeldReadyRefinement
import NonosExtraction.MakeTotalRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem close_ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (S : Nat → Nat → Prop) (h h' : Held) (pid : Std.U32) (key : Std.Usize)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) pid.val) (r : MakeReady h base S)
    (hstep : capabilities.core.life.close h pid key = ok h') :
    MakeReady h' (closeBase base pid.val) S :=
  ready_frame r (close_len P kd base h h' pid key G h64 hclk J hacts r.1 hstep)
    (close_objects P kd base h h' pid key G h64 hclk J hacts hstep)
    (created_bases base S 0 pid.val 0 0 0).2.2.1

theorem leave_ready (base : Formal.Cap.St) (S : Nat → Nat → Prop) (h h' : Held) (group : Std.U32)
    (key : Std.Usize) (tid : Std.U32) (SH : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (r : MakeReady h base S)
    (hstep : capabilities.core.member.leave h group key tid = ok (false, h')) :
    MakeReady h' (leaveBase base tid.val) S :=
  ready_frame r (leave_len h h' group key tid SH ht r.1 hstep)
    (leave_objects h h' group key tid SH ht hstep) (created_bases base S tid.val 0 0 0 0).1

theorem leave_last_ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (S : Nat → Nat → Prop) (h h' : Held) (group : Std.U32)
    (key : Std.Usize) (tid : Std.U32) (SH : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (hn : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hinv : Formal.Cap.Inv P (absI kd base h.tables h.ipc h.clock))
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hsp : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val = group.val)
    (hlive : (absI kd base h.tables h.ipc h.clock).maskOf group.val ≠ none)
    (hlead : tid.val ≠ group.val →
      (absI kd base h.tables h.ipc h.clock).ipc.th group.val = .running ∧
      (absI kd base h.tables h.ipc h.clock).ipc.space group.val = group.val)
    (r : MakeReady h base S)
    (hstep : capabilities.core.member.leave h group key tid = ok (true, h')) :
    MakeReady h' (closeBase (leaveBase base tid.val) group.val) S :=
  ready_frame r
    (leave_last_len P kd base h h' group key tid SH ht hn hpast G h64 hclk hinv J hsp hlive hlead
      r.1 hstep)
    (leave_last_objects P kd base h h' group key tid SH ht hn hpast G h64 hclk hinv J hsp hlive
      hlead hstep)
    (((created_bases (leaveBase base tid.val) S 0 group.val 0 0 0).2.2.1).trans
      (created_bases base S tid.val 0 0 0 0).1)

theorem make_ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h : Held) (pid : Std.U32) (key : Std.Usize)
    (kind : Std.U8) (dst : Std.U32) (S : Nat → Nat → Prop) (hslots : P.slots = 4096)
    (hrow : ∀ T ∈ (tabs h).val, T.slots.length ≤ 4096) (hkd : KindsNamed kd)
    (hcls : ∀ o, P.classOf o (kd kind) = 3)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m,
      (absI kd base (tabs h) h.ipc h.clock).maskOf pid.val = some m →
      base.made pid.val < P.limitOf m)
    (hp : pid.val + 1 ≤ Usize.max) (r : MakeReady h base S) :
    ∃ res h' S', capabilities.core.make.make h pid key kind dst = ok (res, h') ∧
      MakePost P kd base h pid kind dst S res h' ∧
      MakeReady h' (madeBase kd base h pid kind res) S' := by
  obtain ⟨res, h', e, hpost⟩ :=
    make_total P kd base h pid key kind dst S hslots hrow hkd hcls hacts hroom r.2.1 r.2.2 hp r.1
  obtain ⟨S', -, I', C'⟩ := hpost.2.2.2
  exact ⟨res, h', S', e, hpost, make_len h h' pid key kind dst res r.1 e, I', C'⟩

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.close_ready
#print axioms NonosExtraction.SpaceMember.leave_ready
#print axioms NonosExtraction.SpaceMember.leave_last_ready
#print axioms NonosExtraction.SpaceMember.make_ready
