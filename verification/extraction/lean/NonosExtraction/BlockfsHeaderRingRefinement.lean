/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where blockfs writes the header of a generation, on the extracted code of
`src/fs/blockfs/header_lba.rs`.

Headers go round a ring of 256 sectors, one generation each. The theorems:
`header_lba` is the generation modulo 256, always inside the ring, and the
the header of next generation goes in a different sector from those of this one, so a
torn write of a new header never touches the last committed header. It never
fails.
-/

import NonosExtraction.FsBlockfsHeaderLba

open Aeneas Aeneas.Std Result
open nonos_x_fs_blockfs_header_lba

set_option linter.hashCommand false

namespace NonosExtraction.BlockfsHeaderRing

private theorem ring : fs.blockfs.constants.HEADER_RING_SECTORS.val = 256 := by
  unfold fs.blockfs.constants.HEADER_RING_SECTORS; rfl

/-- **A generation header is inside the ring.** -/
theorem header_lba_in_ring (g : Std.U64) :
    ∃ r, fs.blockfs.header_lba.header_lba g = ok r ∧ r.val = g.val % 256 ∧ r.val < 256 := by
  obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists
    (UScalar.rem_spec g (y := fs.blockfs.constants.HEADER_RING_SECTORS) (by rw [ring]; decide))
  rw [ring] at hrv
  exact ⟨r, hr, hrv, by rw [hrv]; exact Nat.mod_lt _ (by decide)⟩

/-- **Consecutive generations never share a header sector.** -/
theorem next_generation_elsewhere (g g' : Std.U64) (h : g'.val = g.val + 1) :
    ∃ r r', fs.blockfs.header_lba.header_lba g = ok r ∧
      fs.blockfs.header_lba.header_lba g' = ok r' ∧ r ≠ r' := by
  obtain ⟨r, hr, hrv, -⟩ := header_lba_in_ring g
  obtain ⟨r', hr', hrv', -⟩ := header_lba_in_ring g'
  refine ⟨r, r', hr, hr', fun e => ?_⟩
  have := congrArg UScalar.val e
  rw [hrv, hrv', h] at this
  omega

#print axioms NonosExtraction.BlockfsHeaderRing.header_lba_in_ring
#print axioms NonosExtraction.BlockfsHeaderRing.next_generation_elsewhere

end NonosExtraction.BlockfsHeaderRing
