/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

A VT-d interrupt remapping table entry, on the extracted code of
`src/arch/x86_64/iommu/remap/irte.rs`.

Under interrupt remapping the MSI of a device names an entry of this table, and
the unit delivers the vector the entry holds to the CPU it names, after
checking the requester against the entry source id. An entry that encoded
one route and decoded as another would deliver the interrupts of a device to the
wrong CPU or vector, or check them against the wrong requester. The theorem:
an entry `encode` builds is present, verifies its source, and reads back the
vector, destination and source id it was built from, in xAPIC and x2APIC
mode alike; in xAPIC mode a destination above 255 is refused.
-/

import NonosExtraction.ModArchX8664IommuRemapIrte.Funs
import Mathlib.Tactic.IntervalCases

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_iommu_remap_irte

set_option linter.hashCommand false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000

namespace NonosExtraction.IrteRoundTrip



private theorem vec_bits (V : BitVec 8) (D : BitVec 32) (k : Nat) (hk : k = 32 ∨ k = 40) (T E : BitVec 64)
    (hT : T = 0#64 ∨ T = 1#64 <<< 4)
    (hE : E = 1#64 <<< 0 ||| T ||| V.setWidth 64 <<< 16 ||| D.setWidth 64 <<< k) :
    (E >>> 16).setWidth 8 = V := by
  subst hE
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  rcases hT with rfl | rfl <;> rcases hk with rfl | rfl <;>
    interval_cases i <;> simp

private theorem dest32_bits (V : BitVec 8) (D : BitVec 32) (T E : BitVec 64)
    (hT : T = 0#64 ∨ T = 1#64 <<< 4)
    (hE : E = 1#64 <<< 0 ||| T ||| V.setWidth 64 <<< 16 ||| D.setWidth 64 <<< 32) :
    (E >>> 32).setWidth 32 = D := by
  subst hE
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  rcases hT with rfl | rfl <;> interval_cases i <;> simp

private theorem dest8_bits (V : BitVec 8) (D : BitVec 32) (hD8 : D.toNat < 256) (T E : BitVec 64)
    (hT : T = 0#64 ∨ T = 1#64 <<< 4)
    (hE : E = 1#64 <<< 0 ||| T ||| V.setWidth 64 <<< 16 ||| D.setWidth 64 <<< 40) :
    ((E >>> 40) &&& 255#64).setWidth 32 = D := by
  subst hE
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  by_cases h8 : i < 8
  · rcases hT with rfl | rfl <;> interval_cases i <;> simp
  · have hz : D.getLsbD i = false := by
      have h256 : 256 ≤ 2 ^ i :=
        calc 256 = 2 ^ 8 := rfl
          _ ≤ 2 ^ i := Nat.pow_le_pow_right (by decide) (by omega)
      exact Nat.testBit_eq_false_of_lt (lt_of_lt_of_le hD8 h256)
    have h255' : (255#32).getLsbD i = false := by
      rw [BitVec.getLsbD_ofNat]
      simp only [Bool.and_eq_false_iff]; right
      exact Nat.testBit_eq_false_of_lt (lt_of_lt_of_le (by decide : 255 < 2 ^ 8)
        (Nat.pow_le_pow_right (by decide) (by omega)))
    simp [BitVec.getLsbD_and, h255', hz]

private theorem src_bits (S : BitVec 16) :
    (1#64 <<< 18 ||| S.setWidth 64).setWidth 16 = S := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp only [BitVec.getLsbD_setWidth, BitVec.getLsbD_or, BitVec.getLsbD_shiftLeft]
  interval_cases i <;> simp

private theorem present_bits (T W D : BitVec 64) :
    (1#64 <<< 0 ||| T ||| W ||| D) &&& 1#64 <<< 0 ≠ 0#64 := by
  intro h
  have := congrArg (fun b : BitVec 64 => b.getLsbD 0) h
  simp at this

private theorem sl0 (x : Std.U64) : x <<< 0#i32 = ok ⟨x.bv.shiftLeft 0⟩ := by
  show UScalar.shiftLeft_IScalar x 0#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sl4 (x : Std.U64) : x <<< 4#i32 = ok ⟨x.bv.shiftLeft 4⟩ := by
  show UScalar.shiftLeft_IScalar x 4#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sl16 (x : Std.U64) : x <<< 16#i32 = ok ⟨x.bv.shiftLeft 16⟩ := by
  show UScalar.shiftLeft_IScalar x 16#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sl18 (x : Std.U64) : x <<< 18#i32 = ok ⟨x.bv.shiftLeft 18⟩ := by
  show UScalar.shiftLeft_IScalar x 18#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sl32 (x : Std.U64) : x <<< 32#i32 = ok ⟨x.bv.shiftLeft 32⟩ := by
  show UScalar.shiftLeft_IScalar x 32#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sl40 (x : Std.U64) : x <<< 40#i32 = ok ⟨x.bv.shiftLeft 40⟩ := by
  show UScalar.shiftLeft_IScalar x 40#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

private theorem sr16 (x : Std.U64) : x >>> 16#i32 = ok ⟨x.bv.ushiftRight 16⟩ := by
  show UScalar.shiftRight_IScalar x 16#i32 = _
  unfold UScalar.shiftRight_IScalar UScalar.shiftRight
  rfl

private theorem sr32 (x : Std.U64) : x >>> 32#i32 = ok ⟨x.bv.ushiftRight 32⟩ := by
  show UScalar.shiftRight_IScalar x 32#i32 = _
  unfold UScalar.shiftRight_IScalar UScalar.shiftRight
  rfl

private theorem sr40 (x : Std.U64) : x >>> 40#i32 = ok ⟨x.bv.ushiftRight 40⟩ := by
  show UScalar.shiftRight_IScalar x 40#i32 = _
  unfold UScalar.shiftRight_IScalar UScalar.shiftRight
  rfl

private theorem cP : arch.x86_64.iommu.remap.irte.PRESENT = ok ⟨(1#u64 : Std.U64).bv.shiftLeft 0⟩ := by
  unfold arch.x86_64.iommu.remap.irte.PRESENT; exact sl0 _

private theorem cT : arch.x86_64.iommu.remap.irte.TRIGGER_LEVEL = ok ⟨(1#u64 : Std.U64).bv.shiftLeft 4⟩ := by
  unfold arch.x86_64.iommu.remap.irte.TRIGGER_LEVEL; exact sl4 _

private theorem cV : arch.x86_64.iommu.remap.irte.VERIFY_SOURCE = ok ⟨(1#u64 : Std.U64).bv.shiftLeft 18⟩ := by
  unfold arch.x86_64.iommu.remap.irte.VERIFY_SOURCE; exact sl18 _

private theorem idx0 (a b : Std.U64) (hp) :
    Array.index_usize (Array.make 2#usize [a, b] hp) 0#usize = ok a := rfl

private theorem idx1 (a b : Std.U64) (hp) :
    Array.index_usize (Array.make 2#usize [a, b] hp) 1#usize = ok b := rfl

private theorem mk_eq {ty : UScalarTy} (x : UScalar ty) (b : BitVec ty.numBits) (h : x.bv = b) :
    ok x = ok (⟨b⟩ : UScalar ty) := by
  cases x; simp_all

set_option hygiene false in
local macro "irte_setup" : tactic => `(tactic| (
  obtain ⟨⟨vb⟩, ⟨db⟩, ⟨sb⟩, level⟩ := route
  unfold arch.x86_64.iommu.remap.irte.encode at h
  cases x2apic <;> cases level
  all_goals (try split_ifs at h with hd)
  all_goals simp only [sl32, sl40, sl16, cP, cT, cV, lift, bind_tc_ok, if_true, if_false,
    Bool.false_eq_true, ok.injEq, Option.some.injEq, reduceCtorEq] at h
  all_goals (first | (exfalso; assumption) | contradiction | skip)
  all_goals subst h
  all_goals simp only [arch.x86_64.iommu.remap.irte.is_present, arch.x86_64.iommu.remap.irte.vector,
    arch.x86_64.iommu.remap.irte.destination, arch.x86_64.iommu.remap.irte.source,
    idx0, idx1, sr16, sr32, sr40, cP, lift, bind_tc_ok, if_true, if_false,
    Bool.false_eq_true]))

set_option hygiene false in
local macro "irte_setup1" : tactic => `(tactic| (
  obtain ⟨⟨vb⟩, ⟨db⟩, ⟨sb⟩, level⟩ := route
  unfold arch.x86_64.iommu.remap.irte.encode at h
  cases level
  all_goals (try split_ifs at h with hd)
  all_goals simp only [sl32, sl40, sl16, cP, cT, cV, lift, bind_tc_ok, if_true, if_false,
    Bool.false_eq_true, ok.injEq, Option.some.injEq, reduceCtorEq] at h
  all_goals (first | (exfalso; assumption) | contradiction | skip)
  all_goals subst h
  all_goals simp only [arch.x86_64.iommu.remap.irte.is_present, arch.x86_64.iommu.remap.irte.vector,
    arch.x86_64.iommu.remap.irte.destination, arch.x86_64.iommu.remap.irte.source,
    idx0, idx1, sr16, sr32, sr40, cP, lift, bind_tc_ok, if_true, if_false,
    Bool.false_eq_true]))

theorem encode_vector (route : arch.x86_64.iommu.remap.irte.Route) (x2apic : Bool)
    (e : Array Std.U64 2#usize)
    (h : arch.x86_64.iommu.remap.irte.encode route x2apic = ok (some e)) :
    arch.x86_64.iommu.remap.irte.vector e = ok route.vector := by
  irte_setup
  all_goals refine mk_eq _ _ (vec_bits vb db _ ?_ _ _ ?_ rfl)
  all_goals (first | exact Or.inl rfl | exact Or.inr rfl)

theorem encode_present (route : arch.x86_64.iommu.remap.irte.Route) (x2apic : Bool)
    (e : Array Std.U64 2#usize)
    (h : arch.x86_64.iommu.remap.irte.encode route x2apic = ok (some e)) :
    arch.x86_64.iommu.remap.irte.is_present e = ok true := by
  irte_setup
  all_goals exact congrArg ok (bne_iff_ne.mpr (fun hz => present_bits _ _ _ (congrArg UScalar.bv hz)))

theorem encode_source (route : arch.x86_64.iommu.remap.irte.Route) (x2apic : Bool)
    (e : Array Std.U64 2#usize)
    (h : arch.x86_64.iommu.remap.irte.encode route x2apic = ok (some e)) :
    arch.x86_64.iommu.remap.irte.source e = ok route.source := by
  irte_setup
  all_goals exact mk_eq _ _ (src_bits sb)

theorem encode_destination_x2apic (route : arch.x86_64.iommu.remap.irte.Route)
    (e : Array Std.U64 2#usize)
    (h : arch.x86_64.iommu.remap.irte.encode route true = ok (some e)) :
    arch.x86_64.iommu.remap.irte.destination e true = ok route.destination := by
  irte_setup1
  all_goals refine mk_eq _ _ (dest32_bits vb db _ _ ?_ rfl)
  all_goals (first | exact Or.inl rfl | exact Or.inr rfl)

theorem encode_destination_xapic (route : arch.x86_64.iommu.remap.irte.Route)
    (e : Array Std.U64 2#usize)
    (h : arch.x86_64.iommu.remap.irte.encode route false = ok (some e)) :
    arch.x86_64.iommu.remap.irte.destination e false = ok route.destination := by
  irte_setup1
  all_goals refine mk_eq _ _ (dest8_bits vb db ?_ _ _ ?_ rfl)
  all_goals (first | exact Or.inl rfl | exact Or.inr rfl |
    (simp only [UScalar.le_equiv] at *; simp [UScalar.val] at *; try omega))

theorem encode_destination (route : arch.x86_64.iommu.remap.irte.Route) (x2apic : Bool)
    (e : Array Std.U64 2#usize)
    (h : arch.x86_64.iommu.remap.irte.encode route x2apic = ok (some e)) :
    arch.x86_64.iommu.remap.irte.destination e x2apic = ok route.destination := by
  cases x2apic
  · exact encode_destination_xapic route e h
  · exact encode_destination_x2apic route e h

/-- **An encoded entry is present and reads back the route it was built from.** -/
theorem encode_round_trip (route : arch.x86_64.iommu.remap.irte.Route) (x2apic : Bool)
    (e : Array Std.U64 2#usize)
    (h : arch.x86_64.iommu.remap.irte.encode route x2apic = ok (some e)) :
    arch.x86_64.iommu.remap.irte.is_present e = ok true ∧
      arch.x86_64.iommu.remap.irte.vector e = ok route.vector ∧
      arch.x86_64.iommu.remap.irte.destination e x2apic = ok route.destination ∧
      arch.x86_64.iommu.remap.irte.source e = ok route.source :=
  ⟨encode_present route x2apic e h, encode_vector route x2apic e h,
    encode_destination route x2apic e h, encode_source route x2apic e h⟩

/-- **In xAPIC mode a destination above 255 is refused, not truncated.** -/
theorem encode_refuses_wide (route : arch.x86_64.iommu.remap.irte.Route)
    (h : 255 < route.destination.val) :
    arch.x86_64.iommu.remap.irte.encode route false = ok none := by
  unfold arch.x86_64.iommu.remap.irte.encode
  have : ¬ route.destination ≤ 255#u32 := fun hl => by
    have := (UScalar.le_equiv _ _).1 hl; simp at this; omega
  simp [this]

#print axioms NonosExtraction.IrteRoundTrip.encode_round_trip
#print axioms NonosExtraction.IrteRoundTrip.encode_refuses_wide

end NonosExtraction.IrteRoundTrip
