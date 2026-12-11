/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where firmware may place the registers of an IOMMU unit, on the extracted code of
`src/arch/x86_64/acpi/parser/other/unit_base.rs`.

The DMAR and IVRS tables name the physical base of each remapping unit
register window. A base laid over RAM or over another unit would let the
the register of kernel writes land in memory it hands out, or program one unit
through another. The theorem: when `check_base` accepts a base, it is nonzero
and page aligned, the window ends within the physical address width of the CPU, it
meets no nonempty RAM range, and it meets no window already kept.
-/

import NonosExtraction.ModArchX8664AcpiParserOtherUnitBase.Funs

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_acpi_parser_other_unit_base

set_option linter.hashCommand false

namespace NonosExtraction.UnitBaseCheck

private theorem bind_ok {α β : Type} {m : Result α} {k : α → Result β} {v : β}
    (h : (m >>= k) = ok v) : ∃ a, m = ok a ∧ k a = ok v := by
  cases m with
  | ok a => exact ⟨a, rfl, h⟩
  | fail e => cases h
  | div => cases h

private theorem any_false {T F : Type} (inst : core.ops.function.FnMut F T Bool) (f : F)
    (hp : ∀ x, ∃ b, inst.call_mut f x = ok (b, f)) :
    ∀ (l : List T) i j, NonosExtraction.Std.iterAny inst l f i = ok (false, j) →
      ∀ x ∈ l, inst.call_mut f x = ok (false, f)
  | [], _, _, _ => by simp
  | y :: ys, i, j, h => by
    obtain ⟨b, hb⟩ := hp y
    simp only [NonosExtraction.Std.iterAny, hb, bind_tc_ok] at h
    cases b
    · intro x hx
      rcases List.mem_cons.1 hx with rfl | hx
      · exact hb
      · exact any_false inst f hp ys _ _ (by simpa using h) x hx
    · simp at h

/-- **An accepted unit base is aligned, in range, and clear of RAM and other units.** -/
theorem check_base_clear (base window : Std.U64) (phys_bits : Std.U32)
    (ram : Slice (Std.U64 × Std.U64)) (kept : Slice Std.U64)
    (h : arch.x86_64.acpi.parser.other.unit_base.check_base base window phys_bits ram kept =
      ok (core.result.Result.Ok ())) :
    base.val ≠ 0 ∧ base.val % 4096 = 0 ∧
      base.val + window.val ≤ (if phys_bits.val < 64 then 2 ^ phys_bits.val else 2 ^ 64 - 1) ∧
      (∀ r ∈ ram.val, ¬ (r.1.val < r.2.val ∧ base.val < r.2.val ∧ r.1.val < base.val + window.val)) ∧
      (∀ k ∈ kept.val, ¬ (base.val < min (k.val + window.val) (2 ^ 64 - 1) ∧
        k.val < base.val + window.val)) := by
  unfold arch.x86_64.acpi.parser.other.unit_base.check_base at h
  by_cases hz : base = 0#u64
  · simp [hz] at h
  have hz' : base.val ≠ 0 := fun e => hz (UScalar.eq_of_val_eq (by simpa using e))
  simp only [hz, if_false, core.num.U64.is_multiple_of, UScalar.is_multiple_of, bind_tc_ok] at h
  by_cases ha : base.val % 4096 = 0
  swap
  · simp [ha] at h
  simp only [ha, show (4096#u64 : Std.U64).val = 4096 from rfl, beq_self_eq_true, if_true] at h
  have htop : ∃ top : Std.U64, (core.num.U64.checked_shl 1#u64 phys_bits >>= fun o =>
      lift (core.option.Option.unwrap_or o core.num.U64.MAX)) = ok top ∧
      top.val = (if phys_bits.val < 64 then 2 ^ phys_bits.val else 2 ^ 64 - 1) := by
    unfold core.num.U64.checked_shl
    by_cases hp : phys_bits.val < 64
    · refine ⟨⟨(1#u64 : Std.U64).bv.shiftLeft phys_bits.val⟩, by simp [hp, lift,
        core.option.Option.unwrap_or], ?_⟩
      have hp' : phys_bits.bv.toNat < 64 := hp
      have : (1#u64 : Std.U64).bv.toNat = 1 := rfl
      simp only [UScalar.val]
      rw [if_pos hp']
      show ((1#u64 : Std.U64).bv <<< phys_bits.bv.toNat).toNat = _
      rw [BitVec.toNat_shiftLeft, this, Nat.one_shiftLeft]
      exact Nat.mod_eq_of_lt (Nat.pow_lt_pow_right (by decide) (by simpa [UScalarTy.numBits] using hp'))
    · refine ⟨core.num.U64.MAX, by simp [hp, lift, core.option.Option.unwrap_or], ?_⟩
      simp only [hp, if_false]
      unfold core.num.U64.MAX; rfl
  obtain ⟨top, htop1, htop2⟩ := htop
  obtain ⟨o, ho, h⟩ := bind_ok h
  obtain ⟨t, ht, h⟩ := bind_ok h
  have : t = top := by
    rw [ho, bind_tc_ok, ht] at htop1; simpa using htop1
  subst this
  simp only [lift, bind_tc_ok] at h
  have s0 := U64.checked_add_bv_spec base window
  cases he : U64.checked_add base window with
  | none => simp [he] at h
  | some e =>
    rw [he] at s0
    obtain ⟨-, hev, -⟩ := s0
    simp only [he] at h
    split_ifs at h with hle
    · have hle' : e.val ≤ t.val := (UScalar.le_equiv _ _).1 hle
      obtain ⟨i0, hi0, h⟩ := bind_ok h
      obtain ⟨r1, hr1, h⟩ := bind_ok h
      obtain ⟨b1, it1⟩ := r1
      cases b1
      swap
      · simp at h
      simp at h
      obtain ⟨i1, hi1, h⟩ := bind_ok h
      obtain ⟨r2, hr2, h⟩ := bind_ok h
      obtain ⟨b2, it2⟩ := r2
      cases b2
      swap
      · simp at h
      simp only [core.slice.Slice.iter, ok.injEq] at hi0 hi1
      subst hi0; subst hi1
      simp only [core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.any,
        List.drop_zero] at hr1 hr2
      obtain ⟨q1, hq1, hq1'⟩ := bind_ok hr1
      obtain ⟨q2, hq2, hq2'⟩ := bind_ok hr2
      simp only [ok.injEq, Prod.mk.injEq] at hq1' hq2'
      obtain ⟨hq1f, -⟩ := hq1'
      obtain ⟨hq2f, -⟩ := hq2'
      obtain ⟨q1b, q1j⟩ := q1
      obtain ⟨q2b, q2j⟩ := q2
      simp only at hq1f hq2f
      subst hq1f; subst hq2f
      have ram_clear := any_false _ _ (fun x => by
        obtain ⟨lo, hi⟩ := x
        simp only [
          arch.x86_64.acpi.parser.other.unit_base.check_base.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool.call_mut]
        by_cases a : lo.val < hi.val <;> by_cases b : base.val < hi.val <;>
          by_cases c : lo.val < e.val <;> simp [a, b, c]) _ _ _ hq1
      have kept_clear := any_false _ _ (fun x => by
        simp only [
          arch.x86_64.acpi.parser.other.unit_base.check_base.closure_1.Insts.CoreOpsFunctionFnMutTupleSharedU64Bool.call_mut,
          lift, bind_tc_ok]
        by_cases a : base.val < (core.num.U64.saturating_add x window).val <;>
          by_cases c : x.val < e.val <;> simp [a, c]) _ _ _ hq2
      refine ⟨hz', ha, by rw [← hev, ← htop2]; exact hle', ?_, ?_⟩
      · rintro ⟨lo, hi⟩ hr ⟨a, b, c⟩
        simp only at a b c
        have := ram_clear _ hr
        simp [arch.x86_64.acpi.parser.other.unit_base.check_base.closure.Insts.CoreOpsFunctionFnMutTupleSharedPairU64U64Bool.call_mut,
          a, b] at this
        omega
      · rintro k hk ⟨a, c⟩
        have := kept_clear _ hk
        have hs : (core.num.U64.saturating_add k window).val = min (k.val + window.val) (2 ^ 64 - 1) := by
          simp only [core.num.U64.saturating_add, UScalar.saturating_add, UScalar.val]
          have hm : UScalar.max .U64 = 2 ^ 64 - 1 := by simp [U64.max_eq]
          rw [hm, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by simp [UScalarTy.numBits])]
          exact Nat.min_comm _ _
        rw [← hs] at a
        simp [arch.x86_64.acpi.parser.other.unit_base.check_base.closure_1.Insts.CoreOpsFunctionFnMutTupleSharedU64Bool.call_mut,
          lift, a] at this
        omega
    · simp at h

#print axioms NonosExtraction.UnitBaseCheck.check_base_clear

end NonosExtraction.UnitBaseCheck
