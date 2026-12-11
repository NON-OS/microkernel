/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which PCI functions the kernel treats as an Intel VMD, on the extracted code of
`src/drivers/pci/vmd/domain/ids.rs`.

A VMD hides the NVMe drives behind it in a domain of its own, which the kernel
then walks. The theorem: `is_intel_vmd` holds exactly for vendor 0x8086 and
one of the thirteen listed device ids, with the slice `contains` Aeneas
defines. It never fails.
-/

import NonosExtraction.DomainIds

open Aeneas Aeneas.Std Result
open nonos_x_domain_ids

set_option linter.hashCommand false

namespace NonosExtraction.VmdIds

/-- The VMD device ids, as numbers. -/
def vmdIds : List Nat :=
  [0x201d, 0x28c0, 0x467f, 0x4c3d, 0x7d0b, 0x9a0b, 0xa77f, 0xad0b, 0xb06f, 0xb60b, 0xb07f,
    0xd70b, 0xd73b]

private theorem any_eq (x : Std.U16) (l : List Std.U16) :
    List.anyM (liftFun2 core.cmp.impls.PartialEqU16.eq x) l = ok (decide (x ∈ l)) := by
  induction l with
  | nil => rfl
  | cons y t ih =>
    simp only [List.anyM, liftFun2, core.cmp.impls.PartialEqU16.eq, bind_tc_ok]
    by_cases h : x = y
    · subst h; simp; rfl
    · simp [h, ih]

private theorem mem_val (d : Std.U16) (l : List Std.U16) :
    d ∈ l ↔ d.val ∈ l.map (·.val) := by
  induction l with
  | nil => simp
  | cons y t ih =>
    simp only [List.mem_cons, List.map_cons, ih]
    constructor
    · rintro (h | h)
      · exact Or.inl (by rw [h])
      · exact Or.inr h
    · rintro (h | h)
      · exact Or.inl (UScalar.eq_of_val_eq h)
      · exact Or.inr h

/-- **An Intel VMD is vendor 0x8086 and a listed device.** -/
theorem is_intel_vmd_is_the_list (vendor device : Std.U16) :
    ids.is_intel_vmd vendor device = ok (decide (vendor.val = 0x8086 ∧ device.val ∈ vmdIds)) := by
  have hi : ids.INTEL.val = 0x8086 := by unfold ids.INTEL; rfl
  have hl : (ids.VMD_DEVICE_IDS.val.map (·.val)) = vmdIds := by
    unfold ids.VMD_DEVICE_IDS; rfl
  unfold ids.is_intel_vmd
  by_cases hv : vendor = ids.INTEL
  · have hvv : vendor.val = 0x8086 := by rw [hv, hi]
    simp only [hv, if_true, lift, bind_tc_ok, core.slice.Slice.contains, Array.to_slice]
    rw [any_eq]
    congr 1
    apply decide_eq_decide.2
    rw [mem_val]
    constructor
    · intro h; exact ⟨hi, by rw [← hl]; exact h⟩
    · intro h; rw [hl]; exact h.2
  · have hvv : vendor.val ≠ 0x8086 := fun e => hv (UScalar.eq_of_val_eq (by rw [e, hi]))
    simp [hv, hvv]

#print axioms NonosExtraction.VmdIds.is_intel_vmd_is_the_list

end NonosExtraction.VmdIds
