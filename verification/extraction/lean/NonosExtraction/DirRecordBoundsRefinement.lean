/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

A directory block read off disk stays inside its own bytes, on the extracted
code of `src/fs/blockfs/dir_block_header.rs`.

A directory record is a 24-byte header and up to seven 64-byte entries. The
block and the count stored in it both come from the disk, so neither is
trusted. The theorems: a block shorter than a full record (472 bytes) is never
accepted as one; `count` never reports more than seven entries whatever the
disk says; and so every entry the count names of an accepted record lies wholly
inside the block.
-/

import NonosExtraction.ModFsBlockfsDirBlockHeader.Funs

open Aeneas Aeneas.Std Result
open nonos_m_fs_blockfs_dir_block_header

set_option linter.hashCommand false

namespace NonosExtraction.DirRecordBounds

private theorem record_bytes : fs.blockfs.dir_block_header.RECORD_BYTES = ok 472#usize := by
  unfold fs.blockfs.dir_block_header.RECORD_BYTES fs.blockfs.dir_consts.MAX_ENTRIES
    fs.blockfs.dir_consts.ENTRY_BYTES fs.blockfs.dir_consts.REC_ENTRY_BASE
  have hmax : 512 ≤ Usize.max := by
    have := Usize.max_succ_eq_pow
    cases System.Platform.numBits_eq <;> simp_all
  obtain ⟨m, hm, hmv⟩ := WP.spec_imp_exists
    (UScalar.mul_spec (x := 7#usize) (y := 64#usize) (by rw [UScalar.max_USize_eq]; simp; omega))
  obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := 24#usize) (y := m) (by
      rw [UScalar.max_USize_eq, hmv]; simp; omega))
  rw [hm]; simp only [bind_tc_ok]; rw [hr]
  congr 1; apply UScalar.eq_of_val_eq; rw [hrv, hmv]; rfl

/-- **A block shorter than a whole record is refused.** -/
theorem short_block_refused (block : Slice Std.U8) (h : block.length < 472) :
    fs.blockfs.dir_block_header.is_record block = ok false := by
  unfold fs.blockfs.dir_block_header.is_record
  have : ¬ Slice.len block >= 472#usize := fun e => by
    have := (UScalar.le_equiv _ _).1 e; rw [Slice.len_val] at this; simp at this
    have : block.length = block.val.length := rfl
    omega
  simp only [record_bytes, bind_tc_ok, this, if_false]

/-- An accepted record is at least 472 bytes long. -/
theorem accepted_is_whole (block : Slice Std.U8)
    (h : fs.blockfs.dir_block_header.is_record block = ok true) : 472 ≤ block.length := by
  by_contra hc
  rw [short_block_refused block (by omega)] at h
  cases h

/-- **The count is never more than seven, whatever the disk holds.** -/
theorem count_clamped (block : Slice Std.U8) (r : Std.Usize)
    (h : fs.blockfs.dir_block_header.count block = ok r) : r.val ≤ 7 := by
  unfold fs.blockfs.dir_block_header.count at h
  cases hr : fs.blockfs.read_u32.read_u32 block fs.blockfs.dir_consts.REC_COUNT_OFFSET with
  | ok v =>
    rw [hr] at h
    simp only [lift, bind_tc_ok, Result.ok.injEq] at h
    subst h
    simp only [core.cmp.impls.OrdUsize.min, fs.blockfs.dir_consts.MAX_ENTRIES]
    split
    · rename_i hlt; have := (UScalar.lt_equiv _ _).1 hlt
      have h7 : (7#usize : Std.Usize).val = 7 := rfl
      omega
    · simp
  | fail e => rw [hr] at h; cases h
  | div => rw [hr] at h; cases h

/-- **Every counted entry of an accepted record is inside the block.** -/
theorem entries_inside (block : Slice Std.U8) (n : Std.Usize)
    (hrec : fs.blockfs.dir_block_header.is_record block = ok true)
    (hn : fs.blockfs.dir_block_header.count block = ok n) (i : Nat) (hi : i < n.val) :
    24 + i * 64 + 64 ≤ block.length := by
  have := accepted_is_whole block hrec
  have := count_clamped block n hn
  omega

#print axioms NonosExtraction.DirRecordBounds.short_block_refused
#print axioms NonosExtraction.DirRecordBounds.accepted_is_whole
#print axioms NonosExtraction.DirRecordBounds.count_clamped
#print axioms NonosExtraction.DirRecordBounds.entries_inside

end NonosExtraction.DirRecordBounds
