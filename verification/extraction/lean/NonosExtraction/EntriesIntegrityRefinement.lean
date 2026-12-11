/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Integrity and confinement over object creation.** The
specification theorems `Formal.Cap.slot_integrity` and
`Formal.Cap.authority_confinement` hold of every core entry refined to
one step or to no change; here `core::create::create`
(`create_refines`), and in `JoinLeaveIntegrityRefinement.lean` the join
of a pid `choose_pid` returned and a leave that does not close. A call
that changes a slot naming an object was made possible by an acting holder of a capability to it,
under `Formal.Cap.Inv`, and holdings stay inside a transfer-closed policy,
under `Formal.Cap.IpcInv`. `same_or_step_integrity` and
`same_or_step_confined` take either a step or a state whose slots are
those of the start.
-/
import NonosExtraction.CapCoreCreateRefinement
import NonosExtraction.CapCoreLifeRunRefinement
import Formal.Cap.Integrity
import Formal.Cap.Confine
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem same_or_step_integrity {P : Formal.Cap.Plat} {s s' : Formal.Cap.St}
    (I : Formal.Cap.Inv P s) (hst : s'.lookup = s.lookup ∨ Formal.Cap.Step P s s')
    {o : Formal.Cap.ObjRef} (hold : s.created o ≠ none) (hc : Formal.Cap.SlotChanged s s' o) :
    ∃ c, Formal.Cap.Acts s c ∧ Formal.Cap.Holds s c o := by
  rcases hst with e | st
  · obtain ⟨x, hx, -⟩ := hc; rw [e] at hx; exact absurd rfl hx
  · exact Formal.Cap.slot_integrity I st hold hc

theorem same_or_step_confined {P : Formal.Cap.Plat} {s s' : Formal.Cap.St}
    (J : Formal.Cap.IpcInv P s) (hst : s'.lookup = s.lookup ∨ Formal.Cap.Step P s s')
    (pas : Formal.Cap.Pid → Formal.Cap.ObjRef → Prop) (hcl : Formal.Cap.TransferClosed pas)
    (hin : ∀ p o, Formal.Cap.Holds s p o → pas p o)
    {p : Formal.Cap.Pid} {o : Formal.Cap.ObjRef} (hold : s.created o ≠ none)
    (hh : Formal.Cap.Holds s' p o) : pas p o := by
  rcases hst with e | st
  · obtain ⟨hd, k, hk, ho⟩ := hh
    exact hin p o ⟨hd, k, by rw [← e]; exact hk, ho⟩
  · exact Formal.Cap.authority_confinement pas hcl hin J st hold hh

/-- `create` either refuses with its tables and clock as they were, or is one step. -/
theorem create_same_or_step (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c dst : Std.U32) (o : Std.U64)
    (kind cls : Std.U8) (rights : Std.U16) (hslots : P.slots = 4096)
    (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hfresh : base.created o.val = none) (hkind : kd kind ≠ .process)
    (hcls : P.classOf o.val (kd kind) = cls.val)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m, (abs kd base t clock).maskOf c.val = some m →
      base.made c.val < P.limitOf m)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (e : capabilities.core.create.create t clock c dst o kind cls rights = ok (r, t', clock')) :
    (abs kd (createBase base c.val o.val (kd kind) rights.val) t' clock').lookup =
        (abs kd base t clock).lookup ∨
      Formal.Cap.Step P (abs kd base t clock)
        (abs kd (createBase base c.val o.val (kd kind) rights.val) t' clock') := by
  have hs := spec_of (create_refines P kd base t clock c dst o kind cls rights hslots hrow hfresh
    hkind hcls hacts hroom) e
  by_cases hr : r = .Ok ()
  · exact Or.inr (hs.1 hr)
  · have e2 := hs.2 hr
    simp only [Prod.mk.injEq] at e2
    obtain ⟨rfl, rfl⟩ := e2
    exact Or.inl rfl

/-- `create` changes a slot only on authority over its object. -/
theorem create_slot_integrity (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c dst : Std.U32) (o : Std.U64)
    (kind cls : Std.U8) (rights : Std.U16) (hslots : P.slots = 4096)
    (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hfresh : base.created o.val = none) (hkind : kd kind ≠ .process)
    (hcls : P.classOf o.val (kd kind) = cls.val)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m, (abs kd base t clock).maskOf c.val = some m →
      base.made c.val < P.limitOf m)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (e : capabilities.core.create.create t clock c dst o kind cls rights = ok (r, t', clock'))
    (I : Formal.Cap.Inv P (abs kd base t clock)) {x : Formal.Cap.ObjRef}
    (hold : (abs kd base t clock).created x ≠ none)
    (hc : Formal.Cap.SlotChanged (abs kd base t clock)
      (abs kd (createBase base c.val o.val (kd kind) rights.val) t' clock') x) :
    ∃ q, Formal.Cap.Acts (abs kd base t clock) q ∧ Formal.Cap.Holds (abs kd base t clock) q x :=
  same_or_step_integrity I (create_same_or_step P kd base t clock c dst o kind cls rights hslots
    hrow hfresh hkind hcls hacts hroom r t' clock' e) hold hc

/-- `create` keeps holdings of the objects there were inside a transfer-closed policy. -/
theorem create_confined (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c dst : Std.U32) (o : Std.U64)
    (kind cls : Std.U8) (rights : Std.U16) (hslots : P.slots = 4096)
    (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hfresh : base.created o.val = none) (hkind : kd kind ≠ .process)
    (hcls : P.classOf o.val (kd kind) = cls.val)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val)
    (hroom : Formal.Cap.Quota (kd kind) → ∀ m, (abs kd base t clock).maskOf c.val = some m →
      base.made c.val < P.limitOf m)
    (r : core.result.Result Unit capabilities.core.types.CapError) (t' : Tables) (clock' : Std.U64)
    (e : capabilities.core.create.create t clock c dst o kind cls rights = ok (r, t', clock'))
    (J : Formal.Cap.IpcInv P (abs kd base t clock))
    (pas : Formal.Cap.Pid → Formal.Cap.ObjRef → Prop) (hcl : Formal.Cap.TransferClosed pas)
    (hin : ∀ p x, Formal.Cap.Holds (abs kd base t clock) p x → pas p x)
    {p : Formal.Cap.Pid} {x : Formal.Cap.ObjRef} (hold : (abs kd base t clock).created x ≠ none)
    (hh : Formal.Cap.Holds (abs kd (createBase base c.val o.val (kd kind) rights.val) t' clock') p x) :
    pas p x :=
  same_or_step_confined J (create_same_or_step P kd base t clock c dst o kind cls rights hslots
    hrow hfresh hkind hcls hacts hroom r t' clock' e) pas hcl hin hold hh

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.same_or_step_integrity
#print axioms NonosExtraction.SpaceMember.same_or_step_confined
#print axioms NonosExtraction.SpaceMember.create_slot_integrity
#print axioms NonosExtraction.SpaceMember.create_confined
