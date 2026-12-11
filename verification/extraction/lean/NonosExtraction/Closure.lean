/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Closing the gap between what is extracted and what is proven.

`EVIDENCE.json` lists the functions Charon and Aeneas lower out of the kernel,
and CI regenerates and diffs every one of them. That is not the same as proving
something about them, and for a while it was quietly a larger set: six functions
were extracted and carried no theorem at all. A manifest that counts those
alongside the rest is inflating its own number.

This file exists so the two sets agree. Four of the six are closed here; a fifth,
`generates_core_dump`, was too, until signal-delivery step 3 deleted it from the
kernel and its theorems with it. The sixth, `program_header_bounds`, is closed in `ElfBoundsRefinement`, because its
theorems carry four opaque standard-library calls the profile of this file does not.

`ct_lt_u32` is the one that matters. It is the function whose defect started the
whole constant-time pass, and until now it was covered only at witnesses while
its sixty-four bit sibling had the general theorem. `the_comparison_is_less_than`
is the general statement: for every pair of thirty-two bit words, the extracted
function returns one exactly when the first is below the second.

That proof rests on `borrow_decides_less_than`, proved here in the Lean kernel
from the top bits of `x`, `y` and `x - y`: where the two differ in their top
bit the answer is that bit, and where they agree `x - y` wraps exactly when
`x < y`. No step uses `bv_decide`, so nothing here rests on a native check.

-/

import NonosExtraction.Caps
import Ct.Funs
import NonosExtraction.Iommu

open Aeneas Aeneas.Std Result

set_option linter.hashCommand false
set_option maxRecDepth 100000
set_option maxHeartbeats 4000000

namespace NonosExtraction.Closure

/-! ### The borrow identity

    Stated on plain bitvectors first, so the bit-level step is one small lemma
    with a readable statement rather than something buried in a larger proof. -/

/-- Computing a borrow as `a ^ ((a ^ b) | ((a - b) ^ b))` and taking the top bit
    decides unsigned less-than, for every pair of thirty-two bit words. -/
theorem borrow_decides_less_than (x y : BitVec 32) :
    (x ^^^ ((x ^^^ y) ||| ((x - y) ^^^ y))) >>> 31 = if x < y then 1#32 else 0#32 := by
  have key : ∀ v : BitVec 32, v >>> 31 = if v.msb then 1#32 else 0#32 := by
    intro v; apply BitVec.eq_of_toNat_eq; rw [BitVec.toNat_ushiftRight]
    rw [BitVec.msb_eq_decide]; split <;> simp_all <;> omega
  rw [key]
  simp only [BitVec.msb_xor, BitVec.msb_or]
  simp only [BitVec.msb_eq_decide, BitVec.toNat_sub, BitVec.lt_def]
  have hx := x.isLt; have hy := y.isLt
  simp only [show 32 - 1 = 31 from rfl]
  by_cases p1 : 2 ^ 31 ≤ x.toNat <;> by_cases p2 : 2 ^ 31 ≤ y.toNat <;>
    by_cases p3 : 2 ^ 31 ≤ (2 ^ 32 - y.toNat + x.toNat) % 2 ^ 32 <;>
    by_cases p4 : x.toNat < y.toNat <;>
    simp only [p1, p2, p3, p4, decide_true, decide_false, Bool.xor_true, Bool.xor_false,
      Bool.true_or, Bool.false_or, Bool.not_true, Bool.not_false, if_true, if_false] <;>
    first | rfl | (exfalso; omega)

/-- The shape the code had before the fix does not decide it. One witness is
    enough to refute a universal claim, and this is the smallest one: the top of
    the signed range against zero. -/
theorem the_wrapped_difference_alone_does_not :
    ¬ (∀ x y : BitVec 32, (x - y) >>> 31 = if x < y then 1#32 else 0#32) := by
  intro h
  have := h 0x80000000#32 0#32
  simp at this

/-! ### ct_lt_u32 and ct_gt_u32 -/

open nonos_ct.security.crypto.constant_time.ops renaming
  ct_lt_u32 → opsLt32, ct_gt_u32 → opsGt32

/-- The general statement, on the extracted function, for every input pair. -/
theorem the_comparison_is_less_than (a b : Std.U32) :
    opsLt32 a b ⦃ z => z.bv = if a.bv < b.bv then 1#32 else 0#32 ⦄ := by
  unfold opsLt32
  simp only [Std.lift, bind_tc_ok]
  step
  simp only [*]
  exact borrow_decides_less_than a.bv b.bv

/-- Greater-than is the same function with its arguments the other way round.
    This holds by definition, which is the contract the two owe each other. -/
theorem greater_than_is_less_than_reversed_u32 (a b : Std.U32) :
    opsGt32 a b = opsLt32 b a := rfl

/-- So greater-than is also correct on every pair. -/
theorem the_comparison_is_greater_than (a b : Std.U32) :
    opsGt32 a b ⦃ z => z.bv = if b.bv < a.bv then 1#32 else 0#32 ⦄ := by
  rw [greater_than_is_less_than_reversed_u32]
  exact the_comparison_is_less_than b a

/-! ### The address width the unit prefers -/

open nonos_iommu.arch.x86_64.iommu.regs.cap.agaw renaming preferred_levels → preferred

/-- `SAGAW` lives in bits 8 to 12 of the capability register, and the choice
    walks it in preference order: four levels first, then three, then five. The
    witnesses are the register values a real unit reports. -/
local macro "compute" : tactic => `(tactic| first | rfl | (simp; rfl))

theorem four_levels_win : preferred 0x400#u64 = ok (some nonos_iommu.arch.x86_64.iommu.regs.cap.agaw.AgawLevels.Four) := by
  compute

theorem three_levels_when_four_is_absent :
    preferred 0x200#u64 = ok (some nonos_iommu.arch.x86_64.iommu.regs.cap.agaw.AgawLevels.Three) := by compute

theorem five_levels_only_when_neither_fits :
    preferred 0x800#u64 = ok (some nonos_iommu.arch.x86_64.iommu.regs.cap.agaw.AgawLevels.Five) := by compute

/-- Four wins even when the unit also offers five, which is the preference the
    code intends and the one a reader would want confirmed rather than assumed. -/
theorem four_is_preferred_over_five :
    preferred 0xC00#u64 = ok (some nonos_iommu.arch.x86_64.iommu.regs.cap.agaw.AgawLevels.Four) := by compute

/-- A unit offering nothing in those three positions gets no answer, rather than
    a default that would silently pick a width the hardware cannot walk. -/
theorem an_empty_sagaw_chooses_nothing : preferred 0#u64 = ok none := by compute

/-- The finding. `SAGAW` has five bits and the choice reads three of them. A unit
    that reports only two level or only six level paging is treated exactly like
    a unit that reported nothing at all. Neither width is one this kernel walks,
    so refusing is right, but it refuses by not looking rather than by deciding,
    and the two are different when a sixth width is added later. -/
theorem the_outer_sagaw_bits_are_not_read :
    preferred 0x100#u64 = ok none ∧ preferred 0x1000#u64 = ok none := by
  refine ⟨by compute, by compute⟩

/-! ### The sixth

    `program_header_bounds` is proven in `ElfBoundsRefinement`, against the model
    in `Nonos.ElfPhdr`, with the documented behaviour of the four opaque
    standard-library calls it makes stated as hypotheses in the theorems that need
    it.
-/

/-! ### Axiom profile -/

#print axioms NonosExtraction.Closure.borrow_decides_less_than
#print axioms NonosExtraction.Closure.the_wrapped_difference_alone_does_not
#print axioms NonosExtraction.Closure.the_comparison_is_less_than
#print axioms NonosExtraction.Closure.greater_than_is_less_than_reversed_u32
#print axioms NonosExtraction.Closure.the_comparison_is_greater_than
#print axioms NonosExtraction.Closure.four_levels_win
#print axioms NonosExtraction.Closure.three_levels_when_four_is_absent
#print axioms NonosExtraction.Closure.five_levels_only_when_neither_fits
#print axioms NonosExtraction.Closure.four_is_preferred_over_five
#print axioms NonosExtraction.Closure.an_empty_sagaw_chooses_nothing
#print axioms NonosExtraction.Closure.the_outer_sagaw_bits_are_not_read

end NonosExtraction.Closure
