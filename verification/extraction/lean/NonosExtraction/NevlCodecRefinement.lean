/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The record head and receipt codecs of the NEVL log through the functions the
crate exports (userland/nonos_eventlog/src/lib.rs), each held to what it writes
and to the decoder reading that back.
-/

import NonosExtraction.Nevl
import NonosExtraction.NevlRoundTrip
import NonosExtraction.NevlReceipt

open Aeneas Aeneas.Std Result
open nonos_nevl NonosExtraction.Nevl

set_option linter.hashCommand false

namespace NonosExtraction.Nevl

/-- `record_head_to_bytes` writes the five fields of a head as little-endian
    bytes, in order: sequence number, time, kind, source, body length. -/
theorem record_head_to_bytes_writes_its_fields (h : record.RecordHead) :
    ∃ a : Std.Array Std.U8 24#usize, record_head_to_bytes h = ok a ∧
      a.val = (core.num.U64.to_le_bytes h.seq).val ++ (core.num.U64.to_le_bytes h.t_ms).val ++
        (core.num.U16.to_le_bytes h.kind).val ++ (core.num.U16.to_le_bytes h.source).val ++
        (core.num.U32.to_le_bytes h.len).val :=
  to_bytes_layout h

/-- What `record_head_to_bytes` writes, followed by any bytes at all,
    `record_head_decode` reads back as the same head. -/
theorem record_head_decode_reads_what_record_head_to_bytes_wrote (h : record.RecordHead)
    (a : Std.Array Std.U8 24#usize) (ha : record_head_to_bytes h = ok a) (rest : List Std.U8)
    (hl : (a.val ++ rest).length ≤ Usize.max) :
    record_head_decode ⟨a.val ++ rest, hl⟩ = ok (core.result.Result.Ok h) :=
  a_record_head_round_trips h a ha rest hl

/-- With room for 65 more bytes, `receipt_encode` appends the id, the ELF
    digest and the admission byte, and `receipt_decode` at the old end of the
    buffer reads the same receipt back and moves its cursor past those bytes,
    whatever follows them. -/
theorem receipt_decode_reads_what_receipt_encode_wrote (r : body.receipt.Receipt)
    (out : alloc.vec.Vec Std.U8) (room : out.val.length + 65 ≤ Usize.max) :
    ∃ out' : alloc.vec.Vec Std.U8, receipt_encode r out = ok out' ∧
      out'.val = out.val ++ r.id.val ++ r.elf_digest.val ++
        [UScalar.cast .U8 (read_discriminant r.admission)] ∧
      ∀ (c : bytes.Cursor) (rest : List Std.U8), c.bytes.val = out'.val ++ rest →
        c.«at».val = out.val.length →
        ∃ e : Std.Usize, e.val = out.val.length + 65 ∧
          receipt_decode c = ok (core.result.Result.Ok r, { c with «at» := e }) := by
  obtain ⟨out', he, hv⟩ := a_receipt_encodes_as_its_fields r out room
  refine ⟨out', he, hv, fun c rest hb hat => a_receipt_reads_back r c out.val rest ?_ hat⟩
  rw [hb, hv]
  simp [List.append_assoc]

/-! ### Axiom profile -/

#print axioms NonosExtraction.Nevl.record_head_to_bytes_writes_its_fields
#print axioms NonosExtraction.Nevl.record_head_decode_reads_what_record_head_to_bytes_wrote
#print axioms NonosExtraction.Nevl.receipt_decode_reads_what_receipt_encode_wrote

end NonosExtraction.Nevl
