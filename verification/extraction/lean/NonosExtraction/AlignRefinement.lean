/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Three implementations of align_up, and they do not agree.

`align_up` and `align_down` are defined independently in `memory/buddy_alloc`,
`memory/layout` and `memory/phys`, and `PhysAddr` and `VirtAddr` carry a fourth
and fifth in `memory/addr`. `memory/boot_memory` had another pair until it was
deleted with the rest of boot_memory, when asid_store took over its
handoff-time writes. They agree on the ordinary case, which is a power of two
alignment well away from the top of the address space, and that is the only case
anybody tests.

They disagree in three places, and each disagreement is a different answer to the
same question rather than a different shade of the same one.

An alignment of zero. Three of them return the value unchanged, silently
declining to align. `PhysAddr::align_up` halts, which `NonosExtraction.AddrPhys`
records.

An alignment that is not a power of two. `memory/phys` divides, so it aligns
correctly to any modulus. `memory/layout` and `memory/buddy_alloc` test
`a & (a - 1)` and return the value unchanged, declining. So `align_up(10, 3)` is
12 in one module and 10 in another, and both are the answer this kernel gives.

Overflow at the top of the address space. `memory/layout` and `memory/phys` add
unchecked and halt, because this kernel builds with overflow checks and panic set
to abort. `memory/buddy_alloc` returns the value unchanged.

That last part is a fix rather than a description. `buddy_alloc` used to return
an address strictly below the value it was asked to round up, through a
`checked_add` whose `None` arm was written `usize::MAX & !(align - 1)`, and
`boot_memory` did the same through `saturating_add` while it existed. It is the
direction that turns a bounds check into a pass. `buddy_alloc` works at `usize`,
whose width Aeneas leaves open, so its top-of-space witness is held on the host
instead (`userland/kernel_proofs`, `align_tests.rs`).

A caller cannot tell which of these it is calling from the name, and the modules
are close enough together that moving a helper between them changes behaviour
with no signal.
-/

import NonosExtraction.Align

open Aeneas Aeneas.Std Result
open nonos_align

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction.Align

/-! ### The ordinary case, where they agree

    A power of two alignment away from the top. This is what every call site
    passes and why the rest of this file has gone unnoticed. -/

theorem on_the_ordinary_case_they_agree :
    layout_align_up 4097#u64 4096#u64 = ok 8192#u64 ∧
    phys_align_up 4097#u64 4096#u64 = ok 8192#u64 := by
  refine ⟨rfl, rfl⟩

theorem the_down_variants_agree_too :
    layout_align_down 4097#u64 4096#u64 = ok 4096#u64 ∧
    phys_align_down 4097#u64 4096#u64 = ok 4096#u64 := by
  refine ⟨rfl, rfl⟩

/-! ### An alignment that is not a power of two -/

/-- `memory/phys` divides, so it rounds ten up to a multiple of three correctly.
    `memory/layout` tests `a & (a - 1)` and hands the value back untouched.
    Both answers ship. -/
theorem a_non_power_of_two_gets_two_different_answers :
    phys_align_up 10#u64 3#u64 = ok 12#u64 ∧
    layout_align_up 10#u64 3#u64 = ok 10#u64 := by
  refine ⟨rfl, rfl⟩

/-- Declining to align is not obviously wrong, but it is silent. The caller gets
    a value that is not aligned and no indication that the request was refused,
    which is the part that matters. -/
theorem declining_is_indistinguishable_from_succeeding :
    layout_align_up 10#u64 3#u64 = ok 10#u64 ∧
    layout_align_up 10#u64 1#u64 = ok 10#u64 := by
  refine ⟨rfl, rfl⟩

/-! ### The top of the address space

    This is the one worth acting on. -/

/-- The two u64 implementations halt at the top of the address space, which is
    a controlled abort under this build profile rather than a wrong answer: an
    address below the input is the answer neither gives. -/
theorem the_unchecked_pair_still_halts :
    layout_align_up 0xFFFFFFFFFFFFFFFF#u64 4096#u64 = fail Error.integerOverflow ∧
    phys_align_up 0xFFFFFFFFFFFFFFFF#u64 4096#u64 = fail Error.integerOverflow := by
  refine ⟨rfl, rfl⟩

/-- `memory/buddy_alloc` declines an alignment of zero the way the others do,
    rather than halting the way `PhysAddr::align_up` does. Only the zero case is
    stated: the rest are at `usize`, which Aeneas models as at least thirty two
    bits, so an arithmetic witness there carries a width side condition not worth
    the noise. -/
theorem buddy_declines_a_zero_alignment :
    buddy_align_up 10#usize 0#usize = ok 10#usize := rfl

/-! ### Alignment of zero -/

/-- All three decline rather than halt, which is the opposite of what
    `PhysAddr::align_up` does with the same argument. -/
theorem zero_alignment_is_declined_here_and_halts_there :
    layout_align_up 4096#u64 0#u64 = ok 4096#u64 ∧
    phys_align_up 4096#u64 0#u64 = ok 4096#u64 ∧
    buddy_align_up 4096#usize 0#usize = ok 4096#usize := by
  refine ⟨rfl, rfl, rfl⟩

/-! ### Axiom profile -/

#print axioms NonosExtraction.Align.buddy_declines_a_zero_alignment
#print axioms NonosExtraction.Align.the_unchecked_pair_still_halts
#print axioms NonosExtraction.Align.on_the_ordinary_case_they_agree
#print axioms NonosExtraction.Align.the_down_variants_agree_too
#print axioms NonosExtraction.Align.a_non_power_of_two_gets_two_different_answers
#print axioms NonosExtraction.Align.declining_is_indistinguishable_from_succeeding
#print axioms NonosExtraction.Align.zero_alignment_is_declined_here_and_halts_there

end NonosExtraction.Align
