/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The relocation gate the loader runs (`src/elf/loader/core/relocate.rs`,
`apply_relative_relocations`) and the page split its store makes
(`src/memory/asid_store/pieces.rs`, `piece`).

The loader applies RELATIVE relocations only; every other type is passed over
and writes nothing. A RELATIVE place is admitted when it is `RELA_WRITE_SIZE`,
eight, aligned and those eight bytes lie inside a writable PT_LOAD (`covers`,
`src/elf/loader/core/writable.rs`); otherwise the image is refused. The store
then writes the word through `asid_store`, which translates and writes one
4 KiB page at a time, each piece running to the end of its page or of the span.

The theorems fix that an admitted write is eight aligned bytes inside a
writable segment, that such a word never crosses a page (so the store writes
one frame), that a misaligned or uncovered place is refused, and that every
piece the split makes stays inside its page. A word that crossed a page was how
the store once wrote into the physically next frame (NKA-2026-020).

The Rust side: `userland/elf_loader_proofs` runs the relocation pass and the
store over a model of consecutive frames, and `userland/mechanism_proofs`
checks `covers` and `piece` with Kani.
-/

namespace Nonos.ElfReloc

/-- `RELA_WRITE_SIZE`: a RELATIVE relocation writes one 64-bit word. -/
def writeSize : Nat := 8

/-- The page size the store splits a span at (`PAGE` in `pieces.rs`). -/
def pageSize : Nat := 4096

/-- What the relocation loop does with one entry. -/
inductive Verdict where
  | skipped
  | written
  | refused
  deriving DecidableEq

/-- One entry of the loop: a type other than RELATIVE is passed over; a
    RELATIVE place is written when it is aligned and covered by a writable
    segment, and refuses the image otherwise. `covered` is the outcome of
    `covers(writable, off, RELA_WRITE_SIZE)`. -/
def gate (relative : Bool) (off : Nat) (covered : Bool) : Verdict :=
  if relative = false then .skipped
  else if off % writeSize = 0 ∧ covered = true then .written
  else .refused

/-- A written place is a RELATIVE one, aligned and covered. -/
theorem written_is_aligned_and_covered (relative : Bool) (off : Nat) (covered : Bool)
    (h : gate relative off covered = .written) :
    relative = true ∧ off % writeSize = 0 ∧ covered = true := by
  unfold gate at h
  by_cases hr : relative = false
  · simp [hr] at h
  · by_cases hc : off % writeSize = 0 ∧ covered = true
    · cases relative <;> simp_all
    · simp [hr, hc] at h

/-- A misaligned RELATIVE place is refused, whatever the segments say. -/
theorem misaligned_is_refused (off : Nat) (covered : Bool) (h : off % writeSize ≠ 0) :
    gate true off covered = .refused := by
  simp [gate, h]

/-- A RELATIVE place outside every writable segment is refused. -/
theorem uncovered_is_refused (off : Nat) : gate true off false = .refused := by
  simp [gate]

/-- Any other relocation type writes nothing. -/
theorem other_types_write_nothing (off : Nat) (covered : Bool) :
    gate false off covered = .skipped := by
  simp [gate]

/-- An aligned word lies in one page: its eight bytes start and end in the
    page its first byte is in. -/
theorem aligned_word_in_one_page (va : Nat) (h : va % writeSize = 0) :
    va % pageSize + writeSize ≤ pageSize := by
  simp only [writeSize, pageSize] at *
  omega

/-- A word that would cross a page end is misaligned, so the gate never
    admits one. -/
theorem crossing_word_is_refused (va : Nat) (covered : Bool)
    (h : pageSize < va % pageSize + writeSize) : gate true va covered = .refused := by
  apply misaligned_is_refused
  intro ha
  have := aligned_word_in_one_page va ha
  omega

/-- The piece of a span `piece` makes when `done` of `total` bytes are
    written: it starts at the byte's offset in its page and runs to the end of
    that page or of the span, whichever is nearer. -/
def pieceLen (at_ done total : Nat) : Nat :=
  min (pageSize - at_ % pageSize) (total - done)

/-- Every piece stays inside its page. -/
theorem piece_in_page (at_ done total : Nat) :
    at_ % pageSize + pieceLen at_ done total ≤ pageSize := by
  have hlt : at_ % pageSize < pageSize := Nat.mod_lt _ (by decide)
  simp only [pieceLen]
  omega

/-- A piece of a nonempty remainder is nonempty, so the split moves on and
    ends after at most `total` pieces. -/
theorem piece_nonempty (at_ done total : Nat) (h : done < total) :
    0 < pieceLen at_ done total := by
  have hlt : at_ % pageSize < pageSize := Nat.mod_lt _ (by decide)
  simp only [pieceLen]
  omega

/-- An aligned word is one piece: the store writes it in one page, so to one
    frame. -/
theorem aligned_word_is_one_piece (va : Nat) (h : va % writeSize = 0) :
    pieceLen va 0 writeSize = writeSize := by
  have := aligned_word_in_one_page va h
  simp only [pieceLen, writeSize, pageSize] at *
  omega

end Nonos.ElfReloc
