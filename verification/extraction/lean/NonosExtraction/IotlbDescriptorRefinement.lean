/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The domain-selective IOTLB invalidation the kernel queues to a VT-d unit, on
the extracted code of `src/arch/x86_64/iommu/unit/queue/descriptor.rs`.

When the mappings change of a domain, the stale translations the unit has cached
must go. A descriptor that named the wrong domain, or the wrong granularity,
would flush someone else entries and leave the stale ones live. The theorem:
`iotlb_domain` builds a descriptor of type IOTLB (2) with domain-selective
granularity (2), the domain ID in bits 31:16 exactly, the drain bits as asked,
and an upper quadword of zero; and `iotlb_global` builds the global flush,
type IOTLB with global granularity (1).
-/

import NonosExtraction.ModArchX8664IommuUnitQueueDescriptor.Funs

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_iommu_unit_queue_descriptor

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction.IotlbDescriptor

private theorem with_did (did : Std.U16) (L : Std.U64) (hL : L.val < 65536) :
    ∃ s, (UScalar.cast .U64 did <<< 16#i32) = ok s ∧ (L ||| s).val = did.val * 65536 + L.val := by
  have hd : did.val < 65536 := did.bv.isLt
  have cd : (UScalar.cast .U64 did).val = did.val := by
    rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt; simp [UScalarTy.numBits]; omega
  obtain ⟨s, hs, hsv, -⟩ := WP.spec_imp_exists
    (U64.ShiftLeft_IScalar_spec (UScalar.cast .U64 did) 16#i32 (by decide) (by decide))
  have h64 : U64.size = 2 ^ 64 := by rw [Std.U64.size_def, Std.U64.numBits_def]; rfl
  have e : (16#i32 : Std.I32).toNat = 16 := rfl
  have hsv' : s.val = did.val * 65536 := by
    rw [hsv, e, cd, Nat.shiftLeft_eq, h64]; apply Nat.mod_eq_of_lt; omega
  refine ⟨s, hs, ?_⟩
  rw [UScalar.val_or, hsv', Nat.lor_comm]
  have := Nat.shiftLeft_add_eq_or_of_lt (a := did.val) (b := L.val) (i := 16) hL
  rw [Nat.shiftLeft_eq, show (2 : Nat) ^ 16 = 65536 from rfl] at this
  omega

private theorem finish (did : Std.U16) (L : Std.U64) (c : Nat) (hc : L.val = c) (hL : c < 65536)
    (h1 : c % 16 = 2) (h2 : c / 16 % 4 = 2) :
    ∃ w, (do
        let i6 ← UScalar.cast .U64 did <<< 16#i32
        ok (Array.make 2#usize [L ||| i6, 0#u64] (by simp))) =
        ok (Array.make 2#usize [w, 0#u64] (by simp)) ∧
      w.val = did.val * 65536 + c ∧
      w.val % 16 = 2 ∧ w.val / 16 % 4 = 2 ∧ w.val / 65536 % 65536 = did.val := by
  have hd : did.val < 65536 := did.bv.isLt
  obtain ⟨s, hs, hv⟩ := with_did did L (by omega)
  refine ⟨L ||| s, by rw [hs]; rfl, by rw [hv, hc], ?_, ?_, ?_⟩ <;> rw [hv, hc] <;> omega

private theorem idx (a : Std.U64) :
    (Array.make 2#usize [a, 0#u64] (by simp)).index_usize 0#usize = ok a := by
  simp [Array.index_usize]; rfl

/-- The low byte: type IOTLB, domain granularity, and the drain bits. -/
def low (dr dw : Bool) : Nat := 0x22 + (if dr then 0x80 else 0) + (if dw then 0x40 else 0)

/-- **The descriptor flushes exactly the named domain.** -/
theorem iotlb_domain_names_the_domain (did : Std.U16) (dr dw : Bool) :
    ∃ w, arch.x86_64.iommu.unit.queue.descriptor.iotlb_domain did dr dw =
        ok (Array.make 2#usize [w, 0#u64]) ∧
      w.val = did.val * 65536 + low dr dw ∧
      w.val % 16 = 2 ∧ w.val / 16 % 4 = 2 ∧ w.val / 65536 % 65536 = did.val := by
  have hd : did.val < 65536 := did.bv.isLt
  have s14 : (1#u64 <<< 4#i32) = ok 16#u64 := by rfl
  have s16 : (1#u64 <<< 6#i32) = ok 64#u64 := by rfl
  have s17 : (1#u64 <<< 7#i32) = ok 128#u64 := by rfl
  have s24 : (2#u64 <<< 4#i32) = ok 32#u64 := by rfl
  cases dr <;> cases dw <;>
    (unfold arch.x86_64.iommu.unit.queue.descriptor.iotlb_domain
      arch.x86_64.iommu.unit.queue.descriptor.iotlb_global
     simp only [lift, bind_tc_ok, arch.x86_64.iommu.unit.queue.descriptor.GRANULARITY_GLOBAL,
      arch.x86_64.iommu.unit.queue.descriptor.GRANULARITY_DOMAIN,
      arch.x86_64.iommu.unit.queue.descriptor.TYPE_IOTLB, s14, s16, s17, s24, idx,
      Bool.false_eq_true, if_false, if_true]
     exact finish did _ (low _ _) rfl (by decide) (by decide) (by decide))

/-- **The global flush is type IOTLB with global granularity.** -/
theorem iotlb_global_is_global (dr dw : Bool) :
    arch.x86_64.iommu.unit.queue.descriptor.iotlb_global dr dw =
      ok (Array.make 2#usize
        [⟨BitVec.ofNat 64 (0x12 + (if dr then 0x80 else 0) + (if dw then 0x40 else 0))⟩, 0#u64]
        (by simp)) := by
  have s14 : (1#u64 <<< 4#i32) = ok 16#u64 := by rfl
  have s16 : (1#u64 <<< 6#i32) = ok 64#u64 := by rfl
  have s17 : (1#u64 <<< 7#i32) = ok 128#u64 := by rfl
  cases dr <;> cases dw <;>
    (unfold arch.x86_64.iommu.unit.queue.descriptor.iotlb_global
     simp only [lift, bind_tc_ok, arch.x86_64.iommu.unit.queue.descriptor.GRANULARITY_GLOBAL,
      arch.x86_64.iommu.unit.queue.descriptor.TYPE_IOTLB, s14, s16, s17,
      Bool.false_eq_true, if_false, if_true]
     rfl)

#print axioms NonosExtraction.IotlbDescriptor.iotlb_domain_names_the_domain
#print axioms NonosExtraction.IotlbDescriptor.iotlb_global_is_global

end NonosExtraction.IotlbDescriptor
