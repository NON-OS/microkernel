/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The ACPI calls only the ACPI owner may make, on the extracted code of
`src/syscall/microkernel/acpi/owner_gate.rs` (module_crate extraction, whose
`Iter::any` is the definition in `NonosExtraction.Std.External`).

The ACPI dispatch refuses a number `owner_only` accepts unless the caller is
the thread group of the ACPI owner. The theorem says `owner_only` accepts exactly
the 25 tags of `OWNER_ONLY`, each its four ASCII bytes read little-endian, and
no other number, and never fails. So adding or dropping a tag in the Rust
fails this theorem until the list here is reviewed with it.
-/

import NonosExtraction.ModSyscallMicrokernelAcpiOwnerGate.Funs

open Aeneas Aeneas.Std Result
open nonos_m_syscall_microkernel_acpi_owner_gate

set_option linter.hashCommand false
set_option maxRecDepth 10000

namespace NonosExtraction.AcpiOwnerOnly

open syscall.microkernel.acpi.owner_gate

/-- The tags, in source order: MTBL MRGN MRIO MRPC MAPW MAEV MASL MSMB MACP
    MAHO MPPF MPDP MAFO MAHE MAPD MAUP MAXP MAMR MAPX MAOG MALP MAFP MRSL MALD
    MATL. -/
def Tags : List Nat :=
  [0x4C42544D, 0x4E47524D, 0x4F49524D, 0x4350524D, 0x5750414D, 0x5645414D, 0x4C53414D,
   0x424D534D, 0x5043414D, 0x4F48414D, 0x4650504D, 0x5044504D, 0x4F46414D, 0x4548414D,
   0x4450414D, 0x5055414D, 0x5058414D, 0x524D414D, 0x5850414D, 0x474F414D, 0x504C414D,
   0x5046414D, 0x4C53524D, 0x444C414D, 0x4C54414D]

/-- The number of a tag, as the closure computes it. -/
def tagOf (a : Array Std.U8 4#usize) : Nat :=
  (core.convert.num.FromU64U32.from (core.num.U32.from_le_bytes a)).val

private theorem closure_is_tag (nr : Std.U64) (a : Array Std.U8 4#usize) :
    owner_only.closure.Insts.CoreOpsFunctionFnMutTupleSharedArrayU84Bool.call_mut nr a =
      ok (decide (tagOf a = nr.val), nr) := by
  simp only [owner_only.closure.Insts.CoreOpsFunctionFnMutTupleSharedArrayU84Bool.call_mut,
    lift, bind_tc_ok, tagOf]
  by_cases h : core.convert.num.FromU64U32.from (core.num.U32.from_le_bytes a) = nr
  · simp [h]
  · have : (core.convert.num.FromU64U32.from (core.num.U32.from_le_bytes a)).val ≠ nr.val :=
      fun e => h (UScalar.eq_of_val_eq e)
    simp [h]
    simpa using this

private theorem any_is_some (nr : Std.U64) :
    ∀ (xs : List (Array Std.U8 4#usize)) (i : Nat), ∃ j,
      NonosExtraction.Std.iterAny
          owner_only.closure.Insts.CoreOpsFunctionFnMutTupleSharedArrayU84Bool xs nr i =
        ok (decide (∃ a ∈ xs, tagOf a = nr.val), j)
  | [], i => ⟨i, by simp [NonosExtraction.Std.iterAny]⟩
  | x :: xs, i => by
    simp only [NonosExtraction.Std.iterAny, closure_is_tag]
    by_cases hx : tagOf x = nr.val
    · have : ∃ a ∈ x :: xs, tagOf a = nr.val := ⟨x, List.mem_cons_self, hx⟩
      rw [decide_eq_true hx, decide_eq_true this]
      exact ⟨i + 1, rfl⟩
    · obtain ⟨j, hj⟩ := any_is_some nr xs (i + 1)
      have e : (∃ a ∈ x :: xs, tagOf a = nr.val) ↔ ∃ a ∈ xs, tagOf a = nr.val := by
        simp [hx]
      rw [decide_eq_false hx, show decide (∃ a ∈ x :: xs, tagOf a = nr.val) =
        decide (∃ a ∈ xs, tagOf a = nr.val) from by simp only [e]]
      exact ⟨j, hj⟩

private theorem tags_of_list : OWNER_ONLY.val.map tagOf = Tags := by
  simp only [OWNER_ONLY]
  rfl

/-- **`owner_only` is membership in the owner list**, and never fails. -/
theorem owner_only_is_membership (nr : Std.U64) :
    syscall.microkernel.acpi.owner_gate.owner_only nr = ok (decide (nr.val ∈ Tags)) := by
  obtain ⟨j, hj⟩ := any_is_some nr OWNER_ONLY.val 0
  simp only [syscall.microkernel.acpi.owner_gate.owner_only, lift, bind_tc_ok,
    core.slice.Slice.iter, core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.any,
    Array.to_slice, List.drop_zero, hj]
  have e : (∃ a ∈ OWNER_ONLY.val, tagOf a = nr.val) ↔ nr.val ∈ Tags := by
    rw [← tags_of_list, List.mem_map]
  simp only [e]
  rfl

#print axioms NonosExtraction.AcpiOwnerOnly.owner_only_is_membership

end NonosExtraction.AcpiOwnerOnly
