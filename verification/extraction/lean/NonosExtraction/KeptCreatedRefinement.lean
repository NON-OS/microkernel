/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The leaves and the close leave the objects, and the base keeps
`created`.** `close_objects`: after `life::close`
(src/capabilities/core/life.rs), as Aeneas extracted it, under the
premises of `close_len`, the `objects` of `Held` are the ones it started
with; its Delete loop keeps them (`close_loop_spec`). `leave_objects` and
`leave_last_objects`: so does `member::leave`, through `abandon_rest` and,
for the last leave, the close `leave_last_close` hands over.
`created_bases`: every base a refinement of a writer of `Held` but `make`
ends in (`leaveBase`, `joinBase`, `closeBase`, `sigBase`, `waitBase`)
records the objects the one it started from does. With `KeptObjectsRefinement.lean`, every writer of
`Held` but `make` leaves the objects and, in the base its refinement ends
in, `created`, so `ObjInv` and `Created` (`MakeCreatedRefinement.lean`)
hold after it for the same pairs; `make` keeps them through `MakePost`.
-/
import NonosExtraction.LenLeaveRefinement
import NonosExtraction.MakeCreatedRefinement
import NonosExtraction.CapCoreNotifyRefinement
import NonosExtraction.CapCoreMemberRefinement
import NonosExtraction.CapCoreClosePostRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem close_objects (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (pid : Std.U32) (key : Std.Usize)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) pid.val)
    (hstep : capabilities.core.life.close h pid key = ok h') : h'.objects = h.objects := by
  unfold capabilities.core.life.close at hstep
  simp only [lift, bind_tc_ok] at hstep
  obtain ⟨b, eo, hstep⟩ := bind_ok_inv hstep
  cases b
  · simp at hstep; rw [← hstep]
  simp only [if_true] at hstep
  have hlv := owned_live h pid key eo
  have hem : ∀ hd : Std.U32, hd.val < (1#usize : Std.Usize).val → cell h.tables ⟨pid, hd⟩ = none := by
    intro hd hlt
    have h0 : hd.val = 0 := by simp at hlt; omega
    unfold cell; split
    · rw [if_neg (fun hc => hc.2 h0)]
    · rfl
  have hreach : Reached P kd (absI kd base h.tables h.ipc h.clock) h.tables h.clock pid.val :=
    ⟨_, DelChain.refl _, rfl, hacts, (cancelGone_self J).symm, rfl⟩
  obtain ⟨R, eR, -, -, o3, o4, o5, o6, o7, G', sr, hl', hcells, hr⟩ := WP.spec_imp_exists
    (close_loop_spec P kd (absI kd base h.tables h.ipc h.clock) h pid (UScalar.cast .Usize pid)
      (cast_u32_usize pid) h64 h 1#usize rfl (rows_refl _) G hlv (by simp) (by simp) hem
      (by simp; omega) hreach)
  rw [eR] at hstep
  obtain ⟨v, v1, v2, o, q, w, i1, n, i2⟩ := R
  simp only [bind_tc_ok] at hstep
  simp only at o3
  subst o3
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, rb⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, sb⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, tb⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, ob⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, mb⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  injection hstep with hh'
  subst hh'
  rfl

theorem leave_objects (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (hstep : capabilities.core.member.leave h group key tid = ok (false, h')) :
    h'.objects = h.objects := by
  rcases leave_shape h h' group key tid S ht false hstep with
    ⟨-, rfl⟩ | ⟨hg, v2, h1, w, i2, -, -, -, -, hobj, -, -, ⟨-, rfl⟩ | ⟨hb, -⟩⟩
  · rfl
  · exact hobj
  · cases hb

theorem leave_last_objects (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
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
    (hstep : capabilities.core.member.leave h group key tid = ok (true, h')) :
    h'.objects = h.objects := by
  obtain ⟨H, hc, G', hclk', J', hacts', -, -, a5, -⟩ := leave_last_close P kd base h h' group key
    tid S ht hn hpast G hclk hinv J hsp hlive hlead hstep
  rw [close_objects P kd _ H h' group key G' h64 hclk' J' hacts' hc, a5]

theorem created_bases (base : Formal.Cap.St) (S : Nat → Nat → Prop) (t p o v c : Nat) :
    (Created (leaveBase base t) S ↔ Created base S) ∧ (Created (joinBase base t) S ↔ Created base S) ∧
    (Created (closeBase base p) S ↔ Created base S) ∧
    (Created (sigBase base o v) S ↔ Created base S) ∧
    (Created (waitBase base c o) S ↔ Created base S) :=
  ⟨Iff.rfl, Iff.rfl, Iff.rfl, Iff.rfl, Iff.rfl⟩

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.close_objects
#print axioms NonosExtraction.SpaceMember.leave_objects
#print axioms NonosExtraction.SpaceMember.leave_last_objects
#print axioms NonosExtraction.SpaceMember.created_bases
