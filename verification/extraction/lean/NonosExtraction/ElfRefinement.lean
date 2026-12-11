/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The relocation of the ELF loader bound, on the extracted code.

An ELF image is attacker-controlled bytes, so the check between a relocation
entry and the word the loader writes is one worth proving over the code rather
than over a model. `covers` (`src/elf/loader/core/writable.rs`) admits a write
of `len` bytes at `offset` only when it lies wholly inside one writable
segment; the relocation pass asks it of every RELATIVE place, with `len` the
eight bytes of `RELA_WRITE_SIZE`, before it stores anything.

The end of the write is formed with `checked_add`, so the case a naive check
gets wrong, a write whose end wraps past the top of the address space, is
refused before any segment is looked at: `a_wrapping_write_is_refused` holds
for every offset and length that wrap and every list of segments. The test
against each segment is the closure `covers` hands to `Iterator::any`; the
theorems below fix it to `Nonos.Bounds.safe`, the hand-written model of an
access inside a buffer. `any` itself is an opaque call in the extracted code
(ASSUMPTIONS.md), so these theorems say what one segment admits, and the host
tests in `userland/mechanism_proofs` and `userland/elf_loader_proofs` run the
whole function over lists of segments.

`program_header_bounds` is proven in `ElfBoundsRefinement`: an accepted
non-empty table ends inside the image, and on every header whose offset fits a
`usize` the function returns the verdict of the `Nonos.ElfPhdr` model.
-/
import NonosExtraction.Elf
import Nonos.Bounds

open Aeneas Aeneas.Std Result
open nonos_elf

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction

open elf.loader.core.writable renaming covers → writeCovered

/-- The test `covers` makes of one segment. -/
abbrev admitsRange :=
  elf.loader.core.writable.covers.closure.Insts.CoreOpsFunctionFnMutTupleSharedRangeBool.call_mut

/-! ### Overflow is refusal, not acceptance -/

/-- A write whose end wraps is refused, whatever segments the image has. A check
    that computed `offset + len` unguarded would compare a small number against
    the segments and admit a write at the top of the address space. -/
theorem a_wrapping_write_is_refused
    (ranges : Slice elf.loader.core.writable.Range) (offset len : Std.U64)
    (h : U64.checked_add offset len = none) :
    writeCovered ranges offset len = ok false := by
  simp [elf.loader.core.writable.covers, Std.lift, h]

/-! ### What one segment admits -/

/-- One segment admits exactly the writes that start at or after its start and
    end at or before its end, and the test leaves its captured bounds as they
    were. -/
theorem a_segment_admits_what_lies_inside (offset «end» : Std.U64)
    (r : elf.loader.core.writable.Range) :
    admitsRange (offset, «end») r
      = ok (decide (r.start.val ≤ offset.val ∧ «end».val ≤ r.«end».val), (offset, «end»)) := by
  simp only [admitsRange,
    elf.loader.core.writable.covers.closure.Insts.CoreOpsFunctionFnMutTupleSharedRangeBool.call_mut]
  by_cases hs : r.start.val ≤ offset.val <;> by_cases he : «end».val ≤ r.«end».val <;>
    simp [hs, he] <;> rfl

/-- What one segment admits is `Nonos.Bounds.safe`: a write of `len` bytes at
    `offset`, measured from the start of the segment inside a buffer the size of the
    segment, stays inside the buffer. -/
theorem a_segment_admits_a_safe_access (offset len : Std.U64) (e : Std.U64)
    (r : elf.loader.core.writable.Range)
    (he : U64.checked_add offset len = some e) (hr : r.start.val ≤ r.«end».val) :
    admitsRange (offset, e) r = ok (true, (offset, e)) ↔
      (r.start.val ≤ offset.val ∧
        Nonos.Bounds.safe ⟨offset.val - r.start.val, len.val, r.«end».val - r.start.val⟩) := by
  have hv : e.val = offset.val + len.val := by
    have := U64.checked_add_bv_spec offset len
    rw [he] at this
    exact this.2.1
  rw [a_segment_admits_what_lies_inside]
  have key : ∀ {α : Type} (P : Prop) {_ : Decidable P} (x : α),
      (ok (decide P, x) : Result (Bool × α)) = ok (true, x) ↔ P := by
    intro α P _ x
    constructor
    · intro h
      injection h with h1
      injection h1 with h2
      exact of_decide_eq_true h2
    · intro hp
      rw [decide_eq_true hp]
  refine (key _ _).trans ?_
  rw [Nonos.Bounds.safe]
  constructor
  · rintro ⟨hs, hend⟩
    exact ⟨hs, by dsimp only at *; omega⟩
  · rintro ⟨hs, hsafe⟩
    exact ⟨hs, by dsimp only at *; omega⟩

/-- The witnesses, so the boundary cases read as values: the whole segment is
    admitted, one byte past its end and one byte below its start are not. -/
theorem the_boundaries_of_a_segment :
    admitsRange (0x1000#u64, 0x2000#u64) ⟨0x1000#u64, 0x2000#u64⟩
        = ok (true, (0x1000#u64, 0x2000#u64)) ∧
    admitsRange (0x1001#u64, 0x2001#u64) ⟨0x1000#u64, 0x2000#u64⟩
        = ok (false, (0x1001#u64, 0x2001#u64)) ∧
    admitsRange (0xFFF#u64, 0x1007#u64) ⟨0x1000#u64, 0x2000#u64⟩
        = ok (false, (0xFFF#u64, 0x1007#u64)) := by
  refine ⟨rfl, rfl, rfl⟩

/-! ### Axiom profile -/

#print axioms NonosExtraction.a_wrapping_write_is_refused
#print axioms NonosExtraction.a_segment_admits_what_lies_inside
#print axioms NonosExtraction.a_segment_admits_a_safe_access
#print axioms NonosExtraction.the_boundaries_of_a_segment

end NonosExtraction
