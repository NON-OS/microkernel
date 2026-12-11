/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where a RELATIVE relocation may write (NKA-2026-020,
src/elf/loader/core/relocate.rs, src/memory/asid_store/pieces.rs).

The loader stores one 8-byte word at the place `r_offset` names. It took the
place when the word lay inside a writable segment, translated the place
page once and wrote all eight bytes through that frame, so a place in the
last seven bytes of a page wrote into the physically next frame. It now also
requires the place to be 8-aligned, and the store splits every write at page
ends and translates each page on its own.

- aligned_word_one_page: an 8-aligned word lies in one 4 KiB page.
- old_rule_took_a_crossing_place: the place 0xffc, inside a segment, was
  taken by the old rule and its word crosses into the next page.
- fixed_rule_refuses_every_crossing_place: no place whose word crosses a page
  end passes the rule now, whatever the segments are.
- piece_in_page: every piece the store writes stays inside its own page,
  whatever the address and length.
- word_is_one_piece: an aligned word is written as one piece of eight bytes.
-/

namespace Formal.Cap.RelocPlace

def PAGE : Nat := 4096
def WORD : Nat := 8

/-- `covers`: the word at `r` lies inside one writable segment `[s, e)`. -/
def covers (segs : List (Nat × Nat)) (r : Nat) : Bool :=
  segs.any fun (s, e) => decide (s ≤ r ∧ r + WORD ≤ e)

def oldRule (segs : List (Nat × Nat)) (r : Nat) : Bool := covers segs r

def fixedRule (segs : List (Nat × Nat)) (r : Nat) : Bool :=
  r % WORD == 0 && covers segs r

/-- The word at `r` touches two pages. -/
def crosses (r : Nat) : Prop := r / PAGE ≠ (r + WORD - 1) / PAGE

theorem aligned_word_one_page (r : Nat) (h : r % WORD = 0) : ¬ crosses r := by
  unfold crosses PAGE WORD at *
  omega

theorem old_rule_took_a_crossing_place :
    oldRule [(0, 2 * PAGE)] 0xffc = true ∧ crosses 0xffc := by
  refine ⟨by decide, ?_⟩
  unfold crosses PAGE WORD
  decide

theorem fixed_rule_refuses_every_crossing_place (segs : List (Nat × Nat)) (r : Nat)
    (h : crosses r) : fixedRule segs r = false := by
  unfold fixedRule
  have hr : r % WORD ≠ 0 := fun h0 => aligned_word_one_page r h0 h
  simp [hr]

/-- One piece of a store (pieces.rs `piece`): the offset of `va + done` in
    its page and the bytes written there, at most to the page end. -/
def pieceOffset (va done : Nat) : Nat := (va + done) % PAGE

def pieceLen (va done total : Nat) : Nat := min (PAGE - pieceOffset va done) (total - done)

theorem piece_in_page (va done total : Nat) :
    pieceOffset va done + pieceLen va done total ≤ PAGE := by
  unfold pieceLen pieceOffset PAGE
  have : (va + done) % 4096 < 4096 := Nat.mod_lt _ (by decide)
  omega

theorem word_is_one_piece (va : Nat) (h : va % WORD = 0) : pieceLen va 0 WORD = WORD := by
  unfold pieceLen pieceOffset PAGE WORD at *
  omega

end Formal.Cap.RelocPlace
