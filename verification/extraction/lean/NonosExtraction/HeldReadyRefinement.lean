/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The premises of `make` hold for the life of `Held`** (F-6, F-7).
`MakeReady h base S`: one member list and one owner per table
(`SameLen`), the allocator invariant for the pairs `S` (`ObjInv`) and
`Created base S`, the state premises `make_total` takes besides those of
the call. `ready_frame`: a writer that keeps `SameLen`, leaves the
objects and ends in a base with the same created objects keeps it.
`run_ready`, `set_mask_ready`, `join_ready` and `open_ready`: run,
`set_mask`, join and open keep it, in the base their refinements end in,
under the premises of their `Len` theorems.
-/
import NonosExtraction.KeptObjectsRefinement
import NonosExtraction.KeptCreatedRefinement
import NonosExtraction.LenMaskRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

def MakeReady (h : Held) (base : Formal.Cap.St) (S : Nat → Nat → Prop) : Prop :=
  SameLen h ∧ ObjInv h.objects S ∧ Created base S

theorem ready_frame {h h' : Held} {base base' : Formal.Cap.St} {S : Nat → Nat → Prop}
    (r : MakeReady h base S) (hl : SameLen h') (ho : h'.objects = h.objects)
    (hc : Created base' S ↔ Created base S) : MakeReady h' base' S :=
  ⟨hl, ho ▸ r.2.1, hc.mpr r.2.2⟩

theorem run_ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (S : Nat → Nat → Prop) (h h' : Held) (pid : Std.U32) (key : Std.Usize)
    (call : capabilities.core.types.Call)
    (res : core.result.Result Unit capabilities.core.waits.Refused)
    (G : Good P kd (tabs h)) (h64 : System.Platform.numBits = 64) (r : MakeReady h base S)
    (e : capabilities.core.life.run h pid key call = ok (res, h')) : MakeReady h' base S :=
  ready_frame r (run_len P kd h h' pid key call res G h64 r.1 e) (run_objects h h' pid key call res e)
    Iff.rfl

theorem set_mask_ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (S : Nat → Nat → Prop) (h h' : Held) (pid : Std.U32) (key : Std.Usize) (m : Std.U64)
    (gone : Std.Usize) (G : Good P kd (tabs h)) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (hceil : Formal.Within m.val P.ceiling) (r : MakeReady h base S)
    (e : capabilities.core.mask.set_mask h pid key m = ok (gone, h')) : MakeReady h' base S :=
  ready_frame r (set_mask_len P kd base h h' pid key m gone G h64 hclk hacts hceil r.1 e)
    (set_mask_objects h h' pid key m gone e) Iff.rfl

theorem join_ready (base : Formal.Cap.St) (S : Nat → Nat → Prop) (h h' : Held) (group : Std.U32)
    (key : Std.Usize) (tid : Std.U32) (SH : IpcShape h.ipc) (r : MakeReady h base S)
    (hstep : capabilities.core.member.join h group key tid = ok h') :
    MakeReady h' (joinBase base tid.val) S :=
  ready_frame r (join_len h h' group key tid SH r.1 hstep) (join_objects h h' group key tid SH hstep)
    (created_bases base S tid.val 0 0 0 0).2.1

theorem open_ready (base : Formal.Cap.St) (S : Nat → Nat → Prop) (h h' : Held) (pid : Std.U32)
    (key : Std.Usize) (mask : Std.U64) (capacity : Std.Usize) (r : MakeReady h base S)
    (hstep : capabilities.core.life.open h pid key mask capacity = ok h') : MakeReady h' base S :=
  ready_frame r (open_len h h' pid key mask capacity r.1 hstep)
    (open_objects h h' pid key mask capacity hstep) Iff.rfl

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.ready_frame
#print axioms NonosExtraction.SpaceMember.run_ready
#print axioms NonosExtraction.SpaceMember.set_mask_ready
#print axioms NonosExtraction.SpaceMember.join_ready
#print axioms NonosExtraction.SpaceMember.open_ready
