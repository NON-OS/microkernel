/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How the SRAT decoder reads multi-byte fields, on the extracted code of
`src/arch/x86_64/acpi/parser/other/srat_decode.rs`.

The SRAT gives each memory range and processor a proximity domain, in fields
read from firmware bytes. A read that ran past the end of an entry would take
the bytes of the next entry for this its base or length. The theorems: `u32_at`
succeeds exactly when the four bytes it reads lie inside the entry, reading
them in little-endian order; and `u64_at`, when it succeeds, is the word at
the offset plus 2^32 times the word four bytes on.
-/

import NonosExtraction.ModArchX8664AcpiParserOtherSratDecode.Funs

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_acpi_parser_other_srat_decode

set_option linter.hashCommand false

namespace NonosExtraction.SratWords

private theorem bind_ok {α β : Type} {m : Result α} {k : α → Result β} {v : β}
    (h : (m >>= k) = ok v) : ∃ a, m = ok a ∧ k a = ok v := by
  cases m with
  | ok a => exact ⟨a, rfl, h⟩
  | fail e => cases h
  | div => cases h

private theorem idx_ok {e : Slice Std.U8} {i : Std.Usize} {x : Std.U8}
    (h : Slice.index_usize e i = ok x) : i.val < e.length ∧ x = e.val[i.val]! := by
  unfold Slice.index_usize at h
  split at h
  · cases h
  · rename_i y hy
    simp only [ok.injEq] at h; subst h
    have := List.getElem?_eq_some_iff.1 (by simpa using hy)
    obtain ⟨hl, hv⟩ := this
    exact ⟨by simpa using hl, by simp [hv.symm, List.getElem!_eq_getElem?_getD, List.getElem?_eq_getElem hl]⟩

/-- **A four-byte read succeeds exactly inside the entry, in little-endian order.** -/
theorem u32_at_inside (e : Slice Std.U8) (at1 : Std.Usize) (v : Std.U32)
    (h : arch.x86_64.acpi.parser.other.srat_decode.u32_at e at1 = ok v) :
    at1.val + 4 ≤ e.length ∧ ∃ a : Array Std.U8 4#usize,
      a.val = [e.val[at1.val]!, e.val[at1.val + 1]!, e.val[at1.val + 2]!, e.val[at1.val + 3]!] ∧
      v = core.num.U32.from_le_bytes a := by
  unfold arch.x86_64.acpi.parser.other.srat_decode.u32_at at h
  obtain ⟨x0, h0, h⟩ := bind_ok h
  obtain ⟨j1, hj1, h⟩ := bind_ok h
  obtain ⟨x1, h1, h⟩ := bind_ok h
  obtain ⟨j2, hj2, h⟩ := bind_ok h
  obtain ⟨x2, h2, h⟩ := bind_ok h
  obtain ⟨j3, hj3, h⟩ := bind_ok h
  obtain ⟨x3, h3, h⟩ := bind_ok h
  simp only [ok.injEq] at h
  have v1 := (UScalar.add_equiv at1 1#usize); rw [hj1] at v1
  have v2 := (UScalar.add_equiv at1 2#usize); rw [hj2] at v2
  have v3 := (UScalar.add_equiv at1 3#usize); rw [hj3] at v3
  simp only at v1 v2 v3
  obtain ⟨b0, e0⟩ := idx_ok h0
  obtain ⟨b1, e1⟩ := idx_ok h1
  obtain ⟨b2, e2⟩ := idx_ok h2
  obtain ⟨b3, e3⟩ := idx_ok h3
  have w1 : j1.val = at1.val + 1 := by simpa using v1.2.1
  have w2 : j2.val = at1.val + 2 := by simpa using v2.2.1
  have w3 : j3.val = at1.val + 3 := by simpa using v3.2.1
  refine ⟨by omega, _, ?_, h.symm⟩
  simp [e0, e1, e2, e3, w1, w2, w3]; rfl

/-- **A four-byte read past the end of the entry never returns a value.** -/
theorem u32_at_outside (e : Slice Std.U8) (at1 : Std.Usize) (v : Std.U32)
    (hl : e.length < at1.val + 4) :
    arch.x86_64.acpi.parser.other.srat_decode.u32_at e at1 ≠ ok v :=
  fun h => absurd (u32_at_inside e at1 v h).1 (by omega)

private theorem sl32 (x : Std.U64) : x <<< 32#i32 = ok ⟨x.bv.shiftLeft 32⟩ := by
  show UScalar.shiftLeft_IScalar x 32#i32 = _
  unfold UScalar.shiftLeft_IScalar UScalar.shiftLeft
  rfl

/-- **A 64-bit field is the low word plus 2^32 times the word after it.** -/
theorem u64_at_words (e : Slice Std.U8) (at1 : Std.Usize) (v : Std.U64)
    (h : arch.x86_64.acpi.parser.other.srat_decode.u64_at e at1 = ok v) :
    ∃ lo hi j, arch.x86_64.acpi.parser.other.srat_decode.u32_at e at1 = ok lo ∧
      j.val = at1.val + 4 ∧ arch.x86_64.acpi.parser.other.srat_decode.u32_at e j = ok hi ∧
      v.val = lo.val + 2 ^ 32 * hi.val := by
  unfold arch.x86_64.acpi.parser.other.srat_decode.u64_at at h
  obtain ⟨lo, hlo, h⟩ := bind_ok h
  simp only [lift, bind_tc_ok] at h
  obtain ⟨j, hj, h⟩ := bind_ok h
  obtain ⟨hi, hhi, h⟩ := bind_ok h
  simp only [bind_tc_ok, sl32, ok.injEq] at h
  have vj := UScalar.add_equiv at1 4#usize; rw [hj] at vj; simp only at vj
  refine ⟨lo, hi, j, hlo, by simpa using vj.2.1, hhi, ?_⟩
  subst h
  have hl : lo.val < 2 ^ 32 := by have := lo.hBounds; simpa [UScalarTy.numBits] using this
  have hh : hi.val < 2 ^ 32 := by have := hi.hBounds; simpa [UScalarTy.numBits] using this
  rw [UScalar.val_or]
  have e1 : (core.convert.num.FromU64U32.from lo).val = lo.val := by
    show (lo.bv.setWidth 64).toNat = lo.bv.toNat
    rw [BitVec.toNat_setWidth]
    exact Nat.mod_eq_of_lt (lt_trans lo.bv.isLt (by decide))
  have e2 : (⟨(core.convert.num.FromU64U32.from hi).bv.shiftLeft 32⟩ : Std.U64).val =
      hi.val <<< 32 := by
    show ((core.convert.num.FromU64U32.from hi).bv <<< 32).toNat = _
    rw [BitVec.toNat_shiftLeft]
    have : (core.convert.num.FromU64U32.from hi).bv.toNat = hi.val := by
      show (hi.bv.setWidth 64).toNat = hi.bv.toNat
      rw [BitVec.toNat_setWidth]
      exact Nat.mod_eq_of_lt (lt_trans hi.bv.isLt (by decide))
    rw [this, Nat.mod_eq_of_lt]
    rw [Nat.shiftLeft_eq]; simp; omega
  rw [e1, e2, Nat.lor_comm, ← Nat.shiftLeft_add_eq_or_of_lt hl, Nat.shiftLeft_eq]
  ring

#print axioms NonosExtraction.SratWords.u32_at_inside
#print axioms NonosExtraction.SratWords.u64_at_words
#print axioms NonosExtraction.SratWords.u32_at_outside

end NonosExtraction.SratWords
