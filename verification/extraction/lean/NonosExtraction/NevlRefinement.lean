/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The header decoder of the NEVL log, on the code extracted from
userland/nonos_eventlog (abi/event_log.md §1): the same files the City reads
every log with, mounted by path into verification/extraction/nevl.
-/

import NonosExtraction.Nevl

open Aeneas Aeneas.Std Result
open nonos_nevl

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction.Nevl

/-! ### The forwarding function adds nothing -/

theorem the_header_decode_wrapper_is_its_method (input : Slice Std.U8) :
    header_decode input = header.LogHeader.decode input := rfl

/-! ### A log too short for its header is refused as truncated -/

/-- Fewer than the 32 bytes of the header: the decoder refuses the log as
    `Truncated`, and reads nothing past the end. -/
theorem a_log_shorter_than_its_header_is_truncated (input : Slice Std.U8)
    (h : input.length < 32) :
    header_decode input = ok (core.result.Result.Err error.LogError.Truncated) := by
  unfold header_decode header.LogHeader.decode
  simp only [core.slice.Slice.get,
    core.slice.index.SliceIndexRangeToUsizeSlice.get, header.HEADER_LEN]
  have : ¬ (32 ≤ input.val.length) := by
    have := h; simp only [Slice.length] at this; omega
  simp [this]

/-! ### The cursor reads what it is asked for -/

/-- With `n` bytes left, the cursor `take n` hands back exactly the next
    `n` bytes and moves on by `n`. -/
theorem take_enough (c : bytes.Cursor) (n : Std.Usize)
    (h : c.«at».val + n.val ≤ c.bytes.length) :
    ∃ (e : Std.Usize) (s : Slice Std.U8), e.val = c.«at».val + n.val ∧
      s.val = c.bytes.val.slice c.«at».val e.val ∧
      bytes.Cursor.take c n = ok (core.result.Result.Ok s, { c with «at» := e }) := by
  have spec := core.num.checked_add_UScalar_bv_spec c.«at» n
  unfold bytes.Cursor.take
  cases hco : core.num.checked_add_UScalar c.«at» n with
  | none =>
    simp only [hco] at spec
    have : c.bytes.length ≤ UScalar.max UScalarTy.Usize := by scalar_tac
    omega
  | some z =>
    simp only [hco] at spec
    have hz : c.«at».val ≤ z.val := by scalar_tac
    have hz' : z.val ≤ c.bytes.val.length := by have := c.bytes.length; simp only [Slice.length] at h; omega
    refine ⟨z, ⟨c.bytes.val.slice c.«at».val z.val, by scalar_tac⟩, spec.2.1, rfl, ?_⟩
    simp [lift, Usize.checked_add, hco, core.slice.Slice.get,
      core.slice.index.SliceIndexRangeUsizeSlice.get, hz, hz']

/-- With `N` bytes left, the cursor `array N` reads exactly the next `N`
    bytes, in order, and moves on by `N`. -/
theorem array_enough (N : Std.Usize) (c : bytes.Cursor)
    (h : c.«at».val + N.val ≤ c.bytes.length) :
    ∃ (e : Std.Usize) (a : Std.Array Std.U8 N), e.val = c.«at».val + N.val ∧
      a.val = c.bytes.val.slice c.«at».val e.val ∧
      bytes.Cursor.array N c = ok (core.result.Result.Ok a, { c with «at» := e }) := by
  obtain ⟨e, s, he, hs, ht⟩ := take_enough c N h
  have hlen : s.val.length = N.val := by
    rw [hs]; simp only [Slice.length] at h; rw [List.slice_length]; omega
  refine ⟨e, ⟨s.val, by simp [hlen]⟩, he, hs, ?_⟩
  unfold bytes.Cursor.array
  simp [ht, lift, Array.to_slice_mut, Array.repeat, Array.to_slice, core.slice.Slice.copy_from_slice,
    core.result.Result.Insts.CoreOpsTry.branch, Array.from_slice, Slice.len, hlen]

/-! ### A log that does not start with NEVL is refused as bad magic -/

/-- A log long enough for its header whose first four bytes are not `NEVL`
    is refused as `BadMagic`, whatever its other bytes. -/
theorem a_log_not_starting_nevl_is_bad_magic (input : Slice Std.U8) (h : 32 ≤ input.length)
    (hm : input.val.take 4 ≠ [78#u8, 69#u8, 86#u8, 76#u8]) :
    header_decode input = ok (core.result.Result.Err error.LogError.BadMagic) := by
  have h' : 32 ≤ input.val.length := by simpa [Slice.length] using h
  obtain ⟨e, a, he, ha, harr⟩ :=
    array_enough 4#usize { bytes := ⟨input.val.slice 0 (32#usize : Std.Usize).val, by simp; scalar_tac⟩, «at» := 0#usize }
      (by simp [Slice.length]; omega)
  have h32 : ((32#usize : Std.Usize).val) ≤ input.length := by simpa using h
  unfold header_decode header.LogHeader.decode
  simp only [core.slice.Slice.get, core.slice.index.SliceIndexRangeToUsizeSlice.get, header.HEADER_LEN,
    bytes.Cursor.new]
  simp only [h32, if_true, bind_tc_ok, harr]
  have hav : a.val = input.val.take 4 := by
    rw [ha]; simp only at he ⊢; rw [he]; simp [List.slice, List.take_take]
  obtain ⟨l, hl⟩ := input
  simp only at hav hm h'
  match l, h' with
  | b0 :: b1 :: b2 :: b3 :: rest, _ =>
  simp [core.result.Result.Insts.CoreOpsTry.branch, core.array.equality.PartialEqArray.ne,
    core.array.equality.PartialEqArray.eq, header.MAGIC, Array.make, hav]
  by_cases h0 : b0.val = 78 <;> by_cases h1 : b1.val = 69 <;> by_cases h2 : b2.val = 86 <;>
    by_cases h3 : b3.val = 76 <;> simp [h0, h1, h2, h3]
  exfalso; apply hm
  have e0 : b0 = 78#u8 := by scalar_tac
  have e1 : b1 = 69#u8 := by scalar_tac
  have e2 : b2 = 86#u8 := by scalar_tac
  have e3 : b3 = 76#u8 := by scalar_tac
  simp [e0, e1, e2, e3]

/-! ### A log of another version, or another header length, is refused -/

set_option maxRecDepth 100000 in
/-- A log that starts with `NEVL`, is long enough for its header, and whose
    version field (bytes 4 and 5, little-endian) is not 1 is refused as
    `BadVersion`, whatever its other bytes. -/
theorem a_log_of_another_version_is_bad_version (b4 b5 : Std.U8) (rest : List Std.U8)
    (hl : (78#u8 :: 69#u8 :: 86#u8 :: 76#u8 :: b4 :: b5 :: rest).length ≤ Usize.max)
    (hr : 26 ≤ rest.length)
    (hv : core.num.U16.from_le_bytes ⟨[b4, b5], rfl⟩ ≠ 1#u16) :
    header_decode ⟨78#u8 :: 69#u8 :: 86#u8 :: 76#u8 :: b4 :: b5 :: rest, hl⟩ =
      ok (core.result.Result.Err error.LogError.BadVersion) := by
  let head : Slice Std.U8 := ⟨(78#u8 :: 69#u8 :: 86#u8 :: 76#u8 :: b4 :: b5 :: rest).slice 0 (32#usize : Std.Usize).val, by have := hl; simp at this ⊢; omega⟩
  have hhead : head.val = 78#u8 :: 69#u8 :: 86#u8 :: 76#u8 :: b4 :: b5 :: rest.take 26 := by
    simp [head, List.slice]
  obtain ⟨e, a, he, ha, harr⟩ := array_enough 4#usize { bytes := head, «at» := 0#usize }
    (by simp [Slice.length, hhead])
  obtain ⟨e2, a2, he2, ha2, harr2⟩ := array_enough 2#usize { bytes := head, «at» := e }
    (by simp [Slice.length, hhead] at he ⊢; omega)
  have hav : a.val = [78#u8, 69#u8, 86#u8, 76#u8] := by
    rw [ha]; simp at he ⊢; rw [he, hhead]; simp
  have ha2v : a2 = ⟨[b4, b5], rfl⟩ := by
    apply Subtype.ext; rw [ha2]; simp at he he2 ⊢; rw [he2, he, hhead]; simp [List.slice]
  have h32 : ((32#usize : Std.Usize).val) ≤ Slice.length (⟨(78#u8 :: 69#u8 :: 86#u8 :: 76#u8 :: b4 :: b5 :: rest), hl⟩ : Slice Std.U8) := by
    simp [Slice.length]; omega
  unfold header_decode header.LogHeader.decode
  simp only [core.slice.Slice.get, core.slice.index.SliceIndexRangeToUsizeSlice.get, header.HEADER_LEN,
    bytes.Cursor.new]
  simp only [h32, if_true, bind_tc_ok]
  rw [harr]
  simp [core.result.Result.Insts.CoreOpsTry.branch, core.array.equality.PartialEqArray.ne,
    core.array.equality.PartialEqArray.eq, header.MAGIC, Array.make, hav, bytes.Cursor.u16, harr2,
    ha2v, lift, header.VERSION]
  intro hx; exfalso; exact hv (by scalar_tac)

set_option maxRecDepth 100000 in
/-- A log of this version whose header-length field (bytes 6 and 7,
    little-endian) is not 32 is refused as `BadHeaderLen`, whatever its other
    bytes. -/
theorem a_log_whose_header_is_not_32_bytes_is_bad_header_len (b4 b5 b6 b7 : Std.U8) (rest : List Std.U8)
    (hl : (78#u8 :: 69#u8 :: 86#u8 :: 76#u8 :: b4 :: b5 :: b6 :: b7 :: rest).length ≤ Usize.max)
    (hr : 24 ≤ rest.length)
    (hv : core.num.U16.from_le_bytes ⟨[b4, b5], rfl⟩ = 1#u16)
    (hn : (core.num.U16.from_le_bytes ⟨[b6, b7], rfl⟩).val ≠ 32) :
    header_decode ⟨78#u8 :: 69#u8 :: 86#u8 :: 76#u8 :: b4 :: b5 :: b6 :: b7 :: rest, hl⟩ =
      ok (core.result.Result.Err error.LogError.BadHeaderLen) := by
  let head : Slice Std.U8 := ⟨(78#u8 :: 69#u8 :: 86#u8 :: 76#u8 :: b4 :: b5 :: b6 :: b7 :: rest).slice 0 (32#usize : Std.Usize).val, by have := hl; simp at this ⊢; omega⟩
  have hhead : head.val = 78#u8 :: 69#u8 :: 86#u8 :: 76#u8 :: b4 :: b5 :: b6 :: b7 :: rest.take 24 := by
    simp [head, List.slice]
  obtain ⟨e, a, he, ha, harr⟩ := array_enough 4#usize { bytes := head, «at» := 0#usize }
    (by simp [Slice.length, hhead])
  obtain ⟨e2, a2, he2, ha2, harr2⟩ := array_enough 2#usize { bytes := head, «at» := e }
    (by simp [Slice.length, hhead] at he ⊢; omega)
  have hav : a.val = [78#u8, 69#u8, 86#u8, 76#u8] := by
    rw [ha]; simp at he ⊢; rw [he, hhead]; simp
  have ha2v : a2 = ⟨[b4, b5], rfl⟩ := by
    apply Subtype.ext; rw [ha2]; simp at he he2 ⊢; rw [he2, he, hhead]; simp [List.slice]
  obtain ⟨e3, a3, he3, ha3, harr3⟩ := array_enough 2#usize { bytes := head, «at» := e2 }
    (by simp [Slice.length, hhead] at he he2 ⊢; omega)
  have ha3v : a3 = ⟨[b6, b7], rfl⟩ := by
    apply Subtype.ext; rw [ha3]; simp at he he2 he3 ⊢; rw [he3, he2, he, hhead]; simp [List.slice]
  have h32 : ((32#usize : Std.Usize).val) ≤ Slice.length (⟨(78#u8 :: 69#u8 :: 86#u8 :: 76#u8 :: b4 :: b5 :: b6 :: b7 :: rest), hl⟩ : Slice Std.U8) := by
    simp [Slice.length]; omega
  unfold header_decode header.LogHeader.decode
  simp only [core.slice.Slice.get, core.slice.index.SliceIndexRangeToUsizeSlice.get, header.HEADER_LEN,
    bytes.Cursor.new]
  simp only [h32, if_true, bind_tc_ok]
  rw [harr]
  simp [core.result.Result.Insts.CoreOpsTry.branch, core.array.equality.PartialEqArray.ne,
    core.array.equality.PartialEqArray.eq, header.MAGIC, Array.make, hav, bytes.Cursor.u16, harr2,
    ha2v, lift, header.VERSION, hv, harr3, ha3v]
  intro hx; exact absurd hx hn

/-! ### Axiom profile -/

#print axioms NonosExtraction.Nevl.the_header_decode_wrapper_is_its_method
#print axioms NonosExtraction.Nevl.a_log_shorter_than_its_header_is_truncated
#print axioms NonosExtraction.Nevl.take_enough
#print axioms NonosExtraction.Nevl.array_enough
#print axioms NonosExtraction.Nevl.a_log_not_starting_nevl_is_bad_magic
#print axioms NonosExtraction.Nevl.a_log_of_another_version_is_bad_version
#print axioms NonosExtraction.Nevl.a_log_whose_header_is_not_32_bytes_is_bad_header_len

end NonosExtraction.Nevl
