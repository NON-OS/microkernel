/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The byte cursor of the NEVL decoder, on the code extracted from
userland/nonos_eventlog (abi/event_log.md §1): the same files the City reads
every log with, mounted by path into verification/extraction/nevl.
-/

import NonosExtraction.Nevl

open Aeneas Aeneas.Std Result
open nonos_nevl

set_option linter.hashCommand false

namespace NonosExtraction.Nevl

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

/-! ### Little-endian bytes read back the number they were made from -/

/-- `from_le_bytes` undoes `to_le_bytes`: a number written little-endian
    reads back as itself. -/
theorem u64_le_roundtrip (x : Std.U64) :
    core.num.U64.from_le_bytes (core.num.U64.to_le_bytes x) = x := by
  rcases x with ⟨b⟩
  simp only [core.num.U64.from_le_bytes, core.num.U64.to_le_bytes]
  congr 1
  have hl : List.map U8.bv (List.map (@UScalar.mk UScalarTy.U8) b.toLEBytes) = b.toLEBytes := by
    rw [List.map_map]; exact List.map_id _
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_cast, hl, BitVec.fromLEBytes_toLEBytes (by decide), BitVec.toNat_cast]

theorem u32_le_roundtrip (x : Std.U32) :
    core.num.U32.from_le_bytes (core.num.U32.to_le_bytes x) = x := by
  rcases x with ⟨b⟩
  simp only [core.num.U32.from_le_bytes, core.num.U32.to_le_bytes]
  congr 1
  have hl : List.map U8.bv (List.map (@UScalar.mk UScalarTy.U8) b.toLEBytes) = b.toLEBytes := by
    rw [List.map_map]; exact List.map_id _
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_cast, hl, BitVec.fromLEBytes_toLEBytes (by decide), BitVec.toNat_cast]

theorem u16_le_roundtrip (x : Std.U16) :
    core.num.U16.from_le_bytes (core.num.U16.to_le_bytes x) = x := by
  rcases x with ⟨b⟩
  simp only [core.num.U16.from_le_bytes, core.num.U16.to_le_bytes]
  congr 1
  have hl : List.map U8.bv (List.map (@UScalar.mk UScalarTy.U8) b.toLEBytes) = b.toLEBytes := by
    rw [List.map_map]; exact List.map_id _
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_cast, hl, BitVec.fromLEBytes_toLEBytes (by decide), BitVec.toNat_cast]

#print axioms NonosExtraction.Nevl.take_enough
#print axioms NonosExtraction.Nevl.array_enough
#print axioms NonosExtraction.Nevl.u64_le_roundtrip
#print axioms NonosExtraction.Nevl.u32_le_roundtrip
#print axioms NonosExtraction.Nevl.u16_le_roundtrip

end NonosExtraction.Nevl
