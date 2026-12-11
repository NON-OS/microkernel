/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The head of a NEVL record, written and read back, on the code extracted from
userland/nonos_eventlog (abi/event_log.md §1): the same files the City reads
every log with, mounted by path into verification/extraction/nevl.
-/

import NonosExtraction.NevlRefinement

open Aeneas Aeneas.Std Result
open nonos_nevl NonosExtraction.Nevl

set_option linter.hashCommand false

namespace NonosExtraction.Nevl

/-! ### The bytes of the head are its fields, in order -/

/-- `to_bytes` lays a head out as its five fields' little-endian bytes, in
    order: sequence number, time, kind, source, body length. -/
theorem to_bytes_layout (h : record.RecordHead) :
    ∃ a : Std.Array Std.U8 24#usize, record.RecordHead.to_bytes h = ok a ∧
      a.val = (core.num.U64.to_le_bytes h.seq).val ++ (core.num.U64.to_le_bytes h.t_ms).val ++
        (core.num.U16.to_le_bytes h.kind).val ++ (core.num.U16.to_le_bytes h.source).val ++
        (core.num.U32.to_le_bytes h.len).val := by
  unfold record.RecordHead.to_bytes
  generalize core.num.U64.to_le_bytes h.seq = A0
  generalize core.num.U64.to_le_bytes h.t_ms = A1
  generalize core.num.U16.to_le_bytes h.kind = A2
  generalize core.num.U16.to_le_bytes h.source = A3
  generalize core.num.U32.to_le_bytes h.len = A4
  obtain ⟨l0, h0⟩ := A0; obtain ⟨l1, h1⟩ := A1; obtain ⟨l2, h2⟩ := A2
  obtain ⟨l3, h3⟩ := A3; obtain ⟨l4, h4⟩ := A4
  simp only [lift, bind_tc_ok, core.array.Array.index_mut, core.ops.index.IndexMutSlice,
    core.slice.index.Slice.index_mut, core.slice.index.SliceIndexRangeUsizeSlice,
    core.slice.index.SliceIndexRangeUsizeSlice.index_mut, Array.to_slice, Array.repeat,
    core.slice.Slice.copy_from_slice]
  simp [Slice.length, Slice.len, Array.from_slice, List.setSlice!, List.slice, h0, h1, h2, h3, h4,
    List.take_append]
  simp [List.take_of_length_le, h0, h1, h2, h3, h4]

/-! ### A record head read back is the head written -/

set_option maxRecDepth 100000 in
/-- Write the head of a record with `to_bytes`, follow it with any bytes at all,
    and `decode` gives back exactly that head: the head has one encoding and
    the decoder reads it. -/
theorem a_record_head_round_trips (h : record.RecordHead) (a : Std.Array Std.U8 24#usize)
    (ha : record.RecordHead.to_bytes h = ok a) (rest : List Std.U8)
    (hl : (a.val ++ rest).length ≤ Usize.max) :
    record_head_decode ⟨a.val ++ rest, hl⟩ = ok (core.result.Result.Ok h) := by
  obtain ⟨a', ha', hval⟩ := to_bytes_layout h
  rw [ha] at ha'; cases ha'
  have hl' := hl
  simp only [hval, List.append_assoc] at hl' ⊢
  rw [a_record_head_reads_back _ _ _ _ _ _ (by simp) (by simp) (by simp) (by simp) (by simp) hl']
  rcases h with ⟨sq, t, k, s, l⟩
  simp only [Subtype.coe_eta, u64_le_roundtrip, u32_le_roundtrip, u16_le_roundtrip]

/-! ### Axiom profile -/

#print axioms NonosExtraction.Nevl.to_bytes_layout
#print axioms NonosExtraction.Nevl.a_record_head_round_trips

end NonosExtraction.Nevl
