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
import NonosExtraction.NevlCursor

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

set_option maxRecDepth 100000 in
/-! ### A well-formed header is read back exactly -/

/-- A log that starts with `NEVL`, version 1 and header length 32, then 16
    bytes of log id and 8 bytes of start time, decodes to exactly that id and
    that time, whatever follows the header. -/
theorem a_well_formed_header_reads_back (id st rest : List Std.U8) (hid : id.length = 16) (hst : st.length = 8)
    (hl : ([78#u8, 69#u8, 86#u8, 76#u8, 1#u8, 0#u8, 32#u8, 0#u8] ++ id ++ st ++ rest).length ≤ Usize.max) :
    header_decode ⟨[78#u8, 69#u8, 86#u8, 76#u8, 1#u8, 0#u8, 32#u8, 0#u8] ++ id ++ st ++ rest, hl⟩ =
      ok (core.result.Result.Ok
        { log_id := ⟨id, by simp [hid]⟩,
          start_ms := core.num.U64.from_le_bytes ⟨st, by simp [hst]⟩ }) := by
  let L := [78#u8, 69#u8, 86#u8, 76#u8, 1#u8, 0#u8, 32#u8, 0#u8] ++ id ++ st ++ rest
  let head : Slice Std.U8 := ⟨L.slice 0 (32#usize : Std.Usize).val, by
    simp [L]; scalar_tac⟩
  have hhead : head.val = [78#u8, 69#u8, 86#u8, 76#u8, 1#u8, 0#u8, 32#u8, 0#u8] ++ id ++ st := by
    simp [head, L, List.slice]
    have h24 : 24 = id.length + st.length := by omega
    rw [h24, List.take_length_add_append, List.take_append_of_le_length (by omega), List.take_length]
  have hlen : head.val.length = 32 := by rw [hhead]; simp [hid, hst]
  obtain ⟨e1, a1, he1, ha1, harr1⟩ := array_enough 4#usize { bytes := head, «at» := 0#usize }
    (by simp [Slice.length, hlen])
  obtain ⟨e2, a2, he2, ha2, harr2⟩ := array_enough 2#usize { bytes := head, «at» := e1 }
    (by simp [Slice.length, hlen] at he1 ⊢; omega)
  obtain ⟨e3, a3, he3, ha3, harr3⟩ := array_enough 2#usize { bytes := head, «at» := e2 }
    (by simp [Slice.length, hlen] at he1 he2 ⊢; omega)
  obtain ⟨e4, a4, he4, ha4, harr4⟩ := array_enough 16#usize { bytes := head, «at» := e3 }
    (by simp [Slice.length, hlen] at he1 he2 he3 ⊢; omega)
  obtain ⟨e5, a5, he5, ha5, harr5⟩ := array_enough 8#usize { bytes := head, «at» := e4 }
    (by simp [Slice.length, hlen] at he1 he2 he3 he4 ⊢; omega)
  simp only at he1 he2 he3 he4 he5 ha1 ha2 ha3 ha4 ha5
  have v1 : a1.val = [78#u8, 69#u8, 86#u8, 76#u8] := by rw [ha1, he1, hhead]; simp [List.slice]
  have v2 : a2 = ⟨[1#u8, 0#u8], rfl⟩ := by
    apply Subtype.ext; rw [ha2, he2, he1, hhead]; simp [List.slice]
  have v3 : a3 = ⟨[32#u8, 0#u8], rfl⟩ := by
    apply Subtype.ext; rw [ha3, he3, he2, he1, hhead]; simp [List.slice]
  have v4 : a4 = ⟨id, by simp [hid]⟩ := by
    apply Subtype.ext; rw [ha4, he4, he3, he2, he1, hhead]; simp [List.slice, hid]
  have v5 : a5 = ⟨st, by simp [hst]⟩ := by
    apply Subtype.ext; rw [ha5, he5, he4, he3, he2, he1, hhead]; simp [List.slice, hid, hst]
  have e5v : e5.val = 32 := by rw [he5, he4, he3, he2, he1]; simp
  have ver : core.num.U16.from_le_bytes ⟨[1#u8, 0#u8], rfl⟩ = 1#u16 := by decide
  have hlv : (core.num.U16.from_le_bytes ⟨[32#u8, 0#u8], rfl⟩).val = 32 := by decide
  have h32 : ((32#usize : Std.Usize).val) ≤
      Slice.length (⟨[78#u8, 69#u8, 86#u8, 76#u8, 1#u8, 0#u8, 32#u8, 0#u8] ++ id ++ st ++ rest, hl⟩ : Slice Std.U8) := by
    simp [Slice.length, hid, hst]; omega
  unfold header_decode header.LogHeader.decode
  simp only [core.slice.Slice.get, core.slice.index.SliceIndexRangeToUsizeSlice.get, header.HEADER_LEN,
    bytes.Cursor.new]
  simp only [h32, if_true, bind_tc_ok]
  rw [harr1]
  simp [core.result.Result.Insts.CoreOpsTry.branch, core.array.equality.PartialEqArray.ne,
    core.array.equality.PartialEqArray.eq, header.MAGIC, Array.make, v1, bytes.Cursor.u16, bytes.Cursor.u64,
    harr2, v2, harr3, v3, harr4, v4, harr5, v5, lift, header.VERSION, ver, hlv, bytes.Cursor.finish,
    Slice.len, hlen]
  have hfin : ∀ h, e5 = Usize.ofNatCore 32 h := fun h => by
    apply UScalar.eq_of_val_eq; simp [e5v]
  rw [hfin]; simp
  cases System.Platform.numBits_eq <;> simp [UScalarTy.numBits, *]

set_option maxRecDepth 100000 in
/-! ### A record head is read back exactly -/

/-- The 24 bytes before every record (sequence number, time, kind, source,
    body length) decode to exactly those fields, each little-endian from its
    own bytes, whatever follows the head. -/
theorem a_record_head_reads_back (sq t k s l rest : List Std.U8) (hsq : sq.length = 8) (ht : t.length = 8)
    (hk : k.length = 2) (hs : s.length = 2) (hln : l.length = 4)
    (hl : (sq ++ (t ++ (k ++ (s ++ (l ++ rest))))).length ≤ Usize.max) :
    record_head_decode ⟨sq ++ (t ++ (k ++ (s ++ (l ++ rest)))), hl⟩ =
      ok (core.result.Result.Ok
        { seq := core.num.U64.from_le_bytes ⟨sq, by simp [hsq]⟩,
          t_ms := core.num.U64.from_le_bytes ⟨t, by simp [ht]⟩,
          kind := core.num.U16.from_le_bytes ⟨k, by simp [hk]⟩,
          source := core.num.U16.from_le_bytes ⟨s, by simp [hs]⟩,
          len := core.num.U32.from_le_bytes ⟨l, by simp [hln]⟩ }) := by
  let c0 : bytes.Cursor := { bytes := ⟨sq ++ (t ++ (k ++ (s ++ (l ++ rest)))), hl⟩, «at» := 0#usize }
  have hlen : 24 ≤ (sq ++ (t ++ (k ++ (s ++ (l ++ rest))))).length := by simp [hsq, ht, hk, hs, hln]; omega
  obtain ⟨e1, a1, he1, ha1, harr1⟩ := array_enough 8#usize c0 (by simp [c0, Slice.length]; omega)
  obtain ⟨e2, a2, he2, ha2, harr2⟩ := array_enough 8#usize { c0 with «at» := e1 }
    (by simp [c0, Slice.length] at he1 ⊢; omega)
  obtain ⟨e3, a3, he3, ha3, harr3⟩ := array_enough 2#usize { c0 with «at» := e2 }
    (by simp [c0, Slice.length] at he1 he2 ⊢; omega)
  obtain ⟨e4, a4, he4, ha4, harr4⟩ := array_enough 2#usize { c0 with «at» := e3 }
    (by simp [c0, Slice.length] at he1 he2 he3 ⊢; omega)
  obtain ⟨e5, a5, he5, ha5, harr5⟩ := array_enough 4#usize { c0 with «at» := e4 }
    (by simp [c0, Slice.length] at he1 he2 he3 he4 ⊢; omega)
  simp only [c0] at he1 he2 he3 he4 he5 ha1 ha2 ha3 ha4 ha5 harr1 harr2 harr3 harr4 harr5
  have v1 : a1 = ⟨sq, by simp [hsq]⟩ := by
    apply Subtype.ext; rw [ha1, he1]; simp [List.slice, List.drop_append, hsq, ht, hk, hs, hln]
  have v2 : a2 = ⟨t, by simp [ht]⟩ := by
    apply Subtype.ext; rw [ha2, he2, he1]; simp [List.slice, hsq, ht]
  have v3 : a3 = ⟨k, by simp [hk]⟩ := by
    apply Subtype.ext; rw [ha3, he3, he2, he1]; simp [List.slice, List.drop_append, hsq, ht, hk]
  have v4 : a4 = ⟨s, by simp [hs]⟩ := by
    apply Subtype.ext; rw [ha4, he4, he3, he2, he1]; simp [List.slice, List.drop_append, hsq, ht, hk, hs]
  have v5 : a5 = ⟨l, by simp [hln]⟩ := by
    apply Subtype.ext; rw [ha5, he5, he4, he3, he2, he1]; simp [List.slice, List.drop_append, hsq, ht, hk, hs, hln]
  unfold record_head_decode record.RecordHead.decode
  simp only [bytes.Cursor.new, bind_tc_ok]
  simp [bytes.Cursor.u64, bytes.Cursor.u16, bytes.Cursor.u32, core.result.Result.Insts.CoreOpsTry.branch,
    lift, harr1, v1, harr2, v2, harr3, v3, harr4, v4, harr5, v5]

/-! ### Axiom profile -/

#print axioms NonosExtraction.Nevl.the_header_decode_wrapper_is_its_method
#print axioms NonosExtraction.Nevl.a_log_shorter_than_its_header_is_truncated
#print axioms NonosExtraction.Nevl.a_log_not_starting_nevl_is_bad_magic
#print axioms NonosExtraction.Nevl.a_log_of_another_version_is_bad_version
#print axioms NonosExtraction.Nevl.a_log_whose_header_is_not_32_bytes_is_bad_header_len
#print axioms NonosExtraction.Nevl.a_well_formed_header_reads_back
#print axioms NonosExtraction.Nevl.a_record_head_reads_back

end NonosExtraction.Nevl
