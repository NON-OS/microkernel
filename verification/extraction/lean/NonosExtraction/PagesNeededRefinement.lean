/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Page counts and rounding up, on the module_crate extraction of
`src/memory/paging/constants/align_funcs.rs`, whose `usize::div_ceil` is the
definition in `NonosExtraction.Std.External` (the older sweep crate keeps it
opaque).

- `pages_needed` is the number of 4 KiB pages that cover `size` bytes:
  `⌈size / 4096⌉`, enough and not one more. It never fails.
- `page_align_up` is the smallest multiple of 4096 at or above the address,
  and fails exactly when that would not fit in 64 bits, rather than wrapping
  to a low address.
-/

import NonosExtraction.ModMemoryPagingConstantsAlignFuncs.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_memory_paging_constants_align_funcs

set_option linter.hashCommand false

namespace NonosExtraction.PagesNeeded

theorem pages_needed_covers (size : Std.Usize) :
    ∃ n, memory.paging.constants.align_funcs.pages_needed size = ok n ∧
      n.val = (size.val + 4095) / 4096 ∧ size.val ≤ n.val * 4096 ∧
      n.val * 4096 < size.val + 4096 := by
  have h2 : size.val < 2 ^ UScalarTy.Usize.numBits := size.bv.isLt
  have hv : (size.val + 4095) / 4096 < 2 ^ UScalarTy.Usize.numBits := by omega
  have hval : (⟨BitVec.ofNat _ ((size.val + 4095) / 4096)⟩ : Std.Usize).val =
      (size.val + 4095) / 4096 := by
    show (BitVec.ofNat _ _).toNat = _
    rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt hv]
  refine ⟨⟨BitVec.ofNat _ ((size.val + 4095) / 4096)⟩, ?_, hval, ?_, ?_⟩
  · simp [memory.paging.constants.align_funcs.pages_needed, core.num.Usize.div_ceil,
      NonosExtraction.Std.divCeil, memory.paging.constants.page_sizes.PAGE_SIZE_4K]
  · rw [hval]; omega
  · rw [hval]; omega

#print axioms NonosExtraction.PagesNeeded.pages_needed_covers

theorem page_align_up_rounds (addr : Std.U64) (h : addr.val + 4095 ≤ U64.max) :
    ∃ r, memory.paging.constants.align_funcs.page_align_up addr = ok r ∧
      r.val = (addr.val + 4095) / 4096 * 4096 := by
  obtain ⟨s, hs, hsv⟩ : ∃ s : Std.U64,
      addr + memory.paging.constants.pt_index.PAGE_OFFSET_MASK = ok s ∧
        s.val = addr.val + 4095 := by
    have e := UScalar.add_equiv addr memory.paging.constants.pt_index.PAGE_OFFSET_MASK
    have hm : memory.paging.constants.pt_index.PAGE_OFFSET_MASK.val = 4095 := by
      simp [memory.paging.constants.pt_index.PAGE_OFFSET_MASK]
    cases hr : (addr + memory.paging.constants.pt_index.PAGE_OFFSET_MASK : Result Std.U64) with
    | ok s => rw [hr] at e; exact ⟨s, rfl, by rw [hm] at e; omega⟩
    | fail _ =>
      rw [hr] at e; rw [U64.max_eq] at h; rw [hm] at e
      simp [UScalarTy.numBits] at e; omega
    | div => rw [hr] at e; exact e.elim
  refine ⟨s &&& ~~~memory.paging.constants.pt_index.PAGE_OFFSET_MASK, by
    simp [memory.paging.constants.align_funcs.page_align_up, hs, lift], ?_⟩
  rw [Bits.land_not_low_mask s _ 12
    (by simp [memory.paging.constants.pt_index.PAGE_OFFSET_MASK]), hsv]
  rfl

theorem page_align_up_refuses_wrap (addr : Std.U64) (h : U64.max < addr.val + 4095) :
    ∃ e, memory.paging.constants.align_funcs.page_align_up addr = fail e := by
  have e := UScalar.add_equiv addr memory.paging.constants.pt_index.PAGE_OFFSET_MASK
  have hm : memory.paging.constants.pt_index.PAGE_OFFSET_MASK.val = 4095 := by
    simp [memory.paging.constants.pt_index.PAGE_OFFSET_MASK]
  cases hr : (addr + memory.paging.constants.pt_index.PAGE_OFFSET_MASK : Result Std.U64) with
  | ok s =>
    rw [hr] at e; obtain ⟨h1, -⟩ := e; rw [hm] at h1
    rw [U64.max_eq] at h; simp [UScalarTy.numBits] at h1; omega
  | fail er => exact ⟨er, by simp [memory.paging.constants.align_funcs.page_align_up, hr]⟩
  | div => rw [hr] at e; exact e.elim

#print axioms NonosExtraction.PagesNeeded.page_align_up_rounds
#print axioms NonosExtraction.PagesNeeded.page_align_up_refuses_wrap

end NonosExtraction.PagesNeeded
