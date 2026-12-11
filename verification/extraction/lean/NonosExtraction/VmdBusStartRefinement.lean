/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where the hidden bus range of a VMD starts, on the extracted code of
`src/drivers/pci/vmd/domain/bus.rs`.

Newer VMDs can start the buses of their domain at 128 or 224 when VMCAP bit 0 says
the start is restricted; VMCONFIG bits 8 and 9 pick which. The theorem:
`bus_start` gives 0 for a device not on the restricted list or one that does
not claim the restriction, and otherwise 0, 128 or 224 by that field, refusing
the reserved fourth value. So every bus start it gives is 0, 128 or 224.
It never fails.
-/

import NonosExtraction.ModDriversPciVmdDomainBus.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_drivers_pci_vmd_domain_bus

set_option linter.hashCommand false

namespace NonosExtraction.VmdBusStart

/-- The bus start the field names of VMCONFIG, if any. -/
def startOf (field : Nat) : Option Nat :=
  if field = 0 then some 0 else if field = 1 then some 128 else if field = 2 then some 224
  else none

private theorem any_eq (x : Std.U16) (l : List Std.U16) :
    List.anyM (liftFun2 core.cmp.impls.PartialEqU16.eq x) l = ok (decide (x ∈ l)) := by
  induction l with
  | nil => rfl
  | cons y t ih =>
    simp only [List.anyM, liftFun2, core.cmp.impls.PartialEqU16.eq, bind_tc_ok]
    by_cases h : x = y
    · subst h; simp; rfl
    · simp [h, ih]

/-- **The bus start is read as the hardware defines it.** -/
theorem bus_start_is_the_rule (device vmcap vmconfig : Std.U16) :
    ∃ o, drivers.pci.vmd.domain.bus.bus_start device vmcap vmconfig = ok o ∧
      o.map (·.val) =
        (if device ∈ drivers.pci.vmd.domain.ids.BUS_RESTRICTED.val ∧ vmcap.val % 2 = 1
         then startOf (vmconfig.val / 256 % 4) else some 0) := by
  have hb : (vmcap &&& 1#u16).val = vmcap.val % 2 := Bits.land_low_mask vmcap _ 1 rfl
  obtain ⟨s, hs, hsv, -⟩ := WP.spec_imp_exists
    (U16.ShiftRight_IScalar_spec vmconfig 8#i32 (by decide) (by decide))
  rw [show (8#i32 : Std.I32).toNat = 8 from rfl, Nat.shiftRight_eq_div_pow] at hsv
  have hf : (s &&& 3#u16).val = vmconfig.val / 256 % 4 := by
    rw [Bits.land_low_mask s _ 2 rfl, hsv]; rfl
  unfold drivers.pci.vmd.domain.bus.bus_start
  simp only [lift, bind_tc_ok, Array.to_slice, core.slice.Slice.contains, any_eq]
  by_cases hr : device ∈ drivers.pci.vmd.domain.ids.BUS_RESTRICTED.val
  · simp only [hr, decide_true, if_true]
    by_cases h0 : vmcap &&& 1#u16 = 0#u16
    · have : vmcap.val % 2 = 0 := by rw [← hb, h0]; rfl
      refine ⟨some 0#u8, by simp only [h0, if_true], ?_⟩
      rw [if_neg (by omega)]; rfl
    · have : vmcap.val % 2 = 1 := by
        have : vmcap.val % 2 ≠ 0 := fun e => h0 (UScalar.eq_of_val_eq (by rw [hb, e]; rfl))
        omega
      simp only [h0, if_false, hs, bind_tc_ok, this, and_self, if_true]
      split
      · rename_i h; exact ⟨_, rfl, by rw [← hf, h]; rfl⟩
      · rename_i h; exact ⟨_, rfl, by rw [← hf, h]; rfl⟩
      · rename_i h; exact ⟨_, rfl, by rw [← hf, h]; rfl⟩
      · rename_i n0 n1 n2
        have v0 : (s &&& 3#u16).val ≠ 0 := fun e => n0 (UScalar.eq_of_val_eq e)
        have v1 : (s &&& 3#u16).val ≠ 1 := fun e => n1 (UScalar.eq_of_val_eq e)
        have v2 : (s &&& 3#u16).val ≠ 2 := fun e => n2 (UScalar.eq_of_val_eq e)
        refine ⟨none, rfl, ?_⟩
        rw [← hf, startOf, if_neg v0, if_neg v1, if_neg v2]; rfl
  · refine ⟨some 0#u8, by simp [hr], ?_⟩
    rw [if_neg (fun h => hr h.1)]; rfl

/-- So every bus start given is 0, 128 or 224. -/
theorem bus_start_values (device vmcap vmconfig : Std.U16) (b : Std.U8)
    (h : drivers.pci.vmd.domain.bus.bus_start device vmcap vmconfig = ok (some b)) :
    b.val = 0 ∨ b.val = 128 ∨ b.val = 224 := by
  obtain ⟨o, ho, hv⟩ := bus_start_is_the_rule device vmcap vmconfig
  rw [h] at ho; cases ho
  simp only [Option.map_some] at hv
  split at hv
  · unfold startOf at hv
    split at hv
    · have := Option.some.inj hv; omega
    · split at hv
      · have := Option.some.inj hv; omega
      · split at hv
        · have := Option.some.inj hv; omega
        · cases hv
  · have := Option.some.inj hv; omega

#print axioms NonosExtraction.VmdBusStart.bus_start_is_the_rule
#print axioms NonosExtraction.VmdBusStart.bus_start_values

end NonosExtraction.VmdBusStart
