/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The receipt body (kind 0x0502, abi/event_log.md), written and read back, on
the code extracted from userland/nonos_eventlog/src/body/receipt.rs. The
admission byte is what the proofs panel shows as the kind of a receipt, so these
theorems tie the shown kind to the byte the log carries.
-/

import NonosExtraction.NevlCursor

open Aeneas Aeneas.Std Result
open nonos_nevl NonosExtraction.Nevl

set_option linter.hashCommand false

namespace NonosExtraction.Nevl

/-- The admission read from a byte is that byte: the kind of a receipt is shown
    exactly as link 5 carries it. -/
theorem an_admission_is_its_byte (v : Std.U8) (a : body.receipt.Admission)
    (h : body.receipt.Admission.from_u8 v = ok (core.result.Result.Ok a)) :
    (UScalar.cast .U8 (read_discriminant a)) = v := by
  unfold body.receipt.Admission.from_u8 at h
  split at h <;> simp_all <;> subst_vars <;> rfl

/-- Any byte but 1, 2, 3 and 4 is refused as `BadValue`. -/
theorem a_byte_outside_one_to_four_is_no_admission (v : Std.U8) (h : v.val < 1 ∨ 4 < v.val) :
    body.receipt.Admission.from_u8 v = ok (core.result.Result.Err error.LogError.BadValue) := by
  unfold body.receipt.Admission.from_u8
  split <;> first | rfl | (exfalso; revert h; decide)

/-- Cloning a byte slice gives the same bytes back. -/
theorem clone_bytes (s : Slice Std.U8) :
    Slice.clone (liftFun1 core.clone.impls.CloneU8.clone) s = ok s := by
  have := Slice.clone_spec (clone := liftFun1 core.clone.impls.CloneU8.clone) (s := s)
    (by intro x _; rfl)
  obtain ⟨s', h1, h2⟩ := Aeneas.Std.WP.spec_imp_exists this
  rw [h1, h2]

/-- Extending a vector by a byte slice that fits appends exactly those bytes. -/
theorem extend_bytes (v : alloc.vec.Vec Std.U8) (s : Slice Std.U8)
    (room : v.val.length + s.val.length ≤ Usize.max) :
    ∃ v' : alloc.vec.Vec Std.U8,
      alloc.vec.Vec.extend_from_slice core.clone.CloneU8 v s = ok v' ∧ v'.val = v.val ++ s.val := by
  unfold alloc.vec.Vec.extend_from_slice
  rw [dif_pos (by simpa [Slice.length] using room)]
  split
  · rename_i s' e
    have e' := e
    simp only [clone_bytes] at e'
    cases e'
    exact ⟨_, rfl, rfl⟩
  · rename_i e; simp only [clone_bytes] at e; cases e
  · rename_i e; simp only [clone_bytes] at e; cases e

/-- A receipt is written as its id, then its ELF digest, then its admission
    byte: 65 bytes after whatever was in the buffer. -/
theorem a_receipt_encodes_as_its_fields (r : body.receipt.Receipt) (out : alloc.vec.Vec Std.U8)
    (room : out.val.length + 65 ≤ Usize.max) :
    ∃ out' : alloc.vec.Vec Std.U8, body.receipt.Receipt.encode r out = ok out' ∧
      out'.val = out.val ++ r.id.val ++ r.elf_digest.val ++ [UScalar.cast .U8 (read_discriminant r.admission)] := by
  unfold body.receipt.Receipt.encode
  have hid : r.id.val.length = 32 := by simp
  have hel : r.elf_digest.val.length = 32 := by simp
  obtain ⟨o1, e1, v1⟩ := extend_bytes out (Array.to_slice r.id) (by simp [Array.to_slice]; omega)
  have l1 : o1.val.length = out.val.length + 32 := by simp [v1, Array.to_slice]
  obtain ⟨o2, e2, v2⟩ := extend_bytes o1 (Array.to_slice r.elf_digest) (by simp [Array.to_slice]; omega)
  have l2 : o2.val.length = out.val.length + 64 := by simp [v2, Array.to_slice]; omega
  simp only [lift, bind_tc_ok, e1, e2, alloc.vec.Vec.push]
  rw [dif_pos (by simp; omega)]
  refine ⟨_, rfl, ?_⟩
  simp [v2, v1, Array.to_slice]

/-- Every admission byte decodes back to that admission. -/
theorem an_admission_reads_back (a : body.receipt.Admission) :
    body.receipt.Admission.from_u8 (UScalar.cast .U8 (read_discriminant a)) =
      ok (core.result.Result.Ok a) := by
  cases a <;> rfl

/-- The 65 bytes `encode` writes, read from wherever they sit in a body,
    decode to the receipt that was written, and the cursor moves past them. -/
theorem a_receipt_reads_back (r : body.receipt.Receipt) (c : bytes.Cursor) (pre rest : List Std.U8)
    (hb : c.bytes.val = pre ++ (r.id.val ++ (r.elf_digest.val ++
      (UScalar.cast .U8 (read_discriminant r.admission) :: rest))))
    (hat : c.«at».val = pre.length) :
    ∃ e : Std.Usize, e.val = pre.length + 65 ∧
      receipt_decode c = ok (core.result.Result.Ok r, { c with «at» := e }) := by
  have hid : r.id.val.length = 32 := by simp
  have hel : r.elf_digest.val.length = 32 := by simp
  have hlen : c.bytes.val.length = pre.length + 65 + rest.length := by
    simp [hb, hid, hel]; omega
  obtain ⟨e1, a1, he1, ha1, harr1⟩ := array_enough 32#usize c (by simp [Slice.length]; omega)
  obtain ⟨e2, a2, he2, ha2, harr2⟩ := array_enough 32#usize { c with «at» := e1 }
    (by simp [Slice.length] at he1 ⊢; omega)
  obtain ⟨e3, a3, he3, ha3, harr3⟩ := array_enough 1#usize { c with «at» := e2 }
    (by simp [Slice.length] at he1 he2 ⊢; omega)
  simp only at he1 he2 he3 ha1 ha2 ha3
  have v1 : a1 = r.id := by
    apply Subtype.ext; rw [ha1, he1, hb, hat]; simp [List.slice, hid]
  have v2 : a2 = r.elf_digest := by
    apply Subtype.ext; rw [ha2, he2, he1, hb, hat]; simp [List.slice, List.drop_append, hid, hel]
  have v3 : a3.val = [UScalar.cast .U8 (read_discriminant r.admission)] := by
    rw [ha3, he3, he2, he1, hb, hat]
    simp [List.slice, List.drop_append, hid, hel, Nat.add_assoc, List.drop_left']
  refine ⟨e3, by simp at he1 he2 he3 ⊢; omega, ?_⟩
  simp only at harr2 harr3
  have i0 : Array.index_usize a3 0#usize = ok (UScalar.cast .U8 (read_discriminant r.admission)) := by
    simp [Array.index_usize, v3]
  unfold receipt_decode body.receipt.Receipt.decode
  simp [bytes.Cursor.u8, core.result.Result.Insts.CoreOpsTry.branch, harr1, harr2, harr3,
    i0, an_admission_reads_back, v1, v2]

/-! ### Axiom profile -/

#print axioms NonosExtraction.Nevl.an_admission_is_its_byte
#print axioms NonosExtraction.Nevl.a_byte_outside_one_to_four_is_no_admission
#print axioms NonosExtraction.Nevl.clone_bytes
#print axioms NonosExtraction.Nevl.extend_bytes
#print axioms NonosExtraction.Nevl.a_receipt_encodes_as_its_fields
#print axioms NonosExtraction.Nevl.an_admission_reads_back
#print axioms NonosExtraction.Nevl.a_receipt_reads_back

end NonosExtraction.Nevl
