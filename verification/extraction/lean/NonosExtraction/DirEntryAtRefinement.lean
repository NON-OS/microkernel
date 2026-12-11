/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where a directory entry starts, on the extracted code of
`src/fs/blockfs/dir_block.rs`.

Each entry of a directory record is 64 bytes after a 24-byte header. The
theorem: for any of the seven entries a record holds, `at` is 24 + 64 i, so
entries never overlap one another or the header, and the last ends at byte
472, the length `DirRecordBounds` shows every accepted record has.
-/

import NonosExtraction.ModFsBlockfsDirBlock.Funs

open Aeneas Aeneas.Std Result
open nonos_m_fs_blockfs_dir_block

set_option linter.hashCommand false

namespace NonosExtraction.DirEntryAt

/-- **Entry i starts at 24 + 64 i.** -/
theorem at_is (i : Std.Usize) (h : i.val < 7) :
    ∃ r, fs.blockfs.dir_block.at i = ok r ∧ r.val = 24 + 64 * i.val ∧ r.val + 64 ≤ 472 := by
  have hmax : 1000 ≤ Usize.max := by
    have := Usize.max_succ_eq_pow
    cases System.Platform.numBits_eq <;> simp_all
  obtain ⟨m, hm, hmv⟩ := WP.spec_imp_exists (UScalar.mul_spec (x := i)
    (y := fs.blockfs.dir_consts.ENTRY_BYTES) (by
      rw [UScalar.max_USize_eq]; unfold fs.blockfs.dir_consts.ENTRY_BYTES; simp; omega))
  have he : fs.blockfs.dir_consts.ENTRY_BYTES.val = 64 := by
    unfold fs.blockfs.dir_consts.ENTRY_BYTES; rfl
  have hb : fs.blockfs.dir_consts.REC_ENTRY_BASE.val = 24 := by
    unfold fs.blockfs.dir_consts.REC_ENTRY_BASE; rfl
  rw [he] at hmv
  obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists (UScalar.add_spec
    (x := fs.blockfs.dir_consts.REC_ENTRY_BASE) (y := m) (by
      rw [UScalar.max_USize_eq, hb, hmv]; omega))
  refine ⟨r, by unfold fs.blockfs.dir_block.at; simp only [hm, bind_tc_ok, hr], ?_, ?_⟩ <;>
    rw [hrv, hb, hmv] <;> omega

#print axioms NonosExtraction.DirEntryAt.at_is

end NonosExtraction.DirEntryAt
