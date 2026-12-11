/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The name every MkData call is held to, on the extracted code of
`src/syscall/microkernel/data/name_shape.rs`.

`data::name::copy_name`, which the MkData read, remove, stat, import and
feed-begin handlers call on the name of every caller, refuses a name unless
`well_formed` accepts it and `is_user_root` does not. The theorems
below say exactly what `well_formed` accepts: a slash, then 1 to 63 bytes, each
an ASCII letter or digit or one of `.`, `_` and `-`, the first of them not a
dot. So no accepted name contains a second slash, which is what keeps every
MkData name a single entry of the data root: no `..`, no directory, nothing
under `/u/`. `is_user_root` is exactly the two bytes `/u`. Neither ever fails.

The byte classes rest on `core::num::{u8}::is_ascii_alphanumeric`, defined in
`NonosExtraction.Std.External` as `core` defines it.
-/

import NonosExtraction.ModSyscallMicrokernelDataNameShape.Funs

open Aeneas Aeneas.Std Result
open nonos_m_syscall_microkernel_data_name_shape

set_option linter.hashCommand false

namespace NonosExtraction.DataNameShape

open syscall.microkernel.data.name_shape

/-- A byte a data name may hold after its leading slash. -/
def NameByte (b : Std.U8) : Prop :=
  (48 ≤ b.val ∧ b.val ≤ 57) ∨ (65 ≤ b.val ∧ b.val ≤ 90) ∨ (97 ≤ b.val ∧ b.val ≤ 122) ∨
    b.val = 46 ∨ b.val = 95 ∨ b.val = 45

instance (b : Std.U8) : Decidable (NameByte b) := by unfold NameByte; infer_instance

private theorem closure_is_name_byte (c : well_formed.closure) (b : Std.U8) :
    well_formed.closure.Insts.CoreOpsFunctionFnMutTupleSharedU8Bool.call_mut c b =
      ok (decide (NameByte b), c) := by
  simp only [well_formed.closure.Insts.CoreOpsFunctionFnMutTupleSharedU8Bool.call_mut,
    well_formed.closure.Insts.CoreOpsFunctionFnTupleSharedU8Bool.call,
    core.num.U8.is_ascii_alphanumeric, bind_tc_ok]
  by_cases h : (48 ≤ b.val ∧ b.val ≤ 57) ∨ (65 ≤ b.val ∧ b.val ≤ 90) ∨
      (97 ≤ b.val ∧ b.val ≤ 122)
  · simp only [h, decide_true, ite_true]
    have : NameByte b := by unfold NameByte; omega
    simp [this]
  · simp only [h, decide_false, Bool.false_eq_true, ite_false]
    split
    · simp only [bind_tc_ok]
      rw [decide_eq_true (by unfold NameByte; right; right; right; decide)]
    · simp only [bind_tc_ok]
      rw [decide_eq_true (by unfold NameByte; right; right; right; decide)]
    · simp only [bind_tc_ok]
      rw [decide_eq_true (by unfold NameByte; right; right; right; decide)]
    · rename_i _ n46 n95 n45
      have v : ∀ k : Std.U8, b ≠ k → b.val ≠ k.val := fun k hk e => hk (UScalar.eq_of_val_eq e)
      have h46 : b.val ≠ 46 := v _ n46
      have h95 : b.val ≠ 95 := v _ n95
      have h45 : b.val ≠ 45 := v _ n45
      have : ¬ NameByte b := by unfold NameByte; omega
      simp [this]

private theorem all_is_every (c : well_formed.closure) :
    ∀ (xs : List Std.U8) (i : Nat),
      ∃ j, NonosExtraction.Std.iterAll
          well_formed.closure.Insts.CoreOpsFunctionFnMutTupleSharedU8Bool xs c i =
        ok (decide (∀ b ∈ xs, NameByte b), j)
  | [], i => ⟨i, by simp [NonosExtraction.Std.iterAll]⟩
  | x :: xs, i => by
    simp only [NonosExtraction.Std.iterAll, closure_is_name_byte, bind_tc_ok]
    by_cases hx : NameByte x
    · obtain ⟨j, hj⟩ := all_is_every c xs (i + 1)
      exact ⟨j, by simp [hx, hj]⟩
    · exact ⟨i + 1, by simp [hx]⟩

/-- `well_formed` accepts exactly the names of the documented shape. -/
theorem well_formed_is_slash_then_name_bytes (nm : Slice Std.U8) :
    syscall.microkernel.data.name_shape.well_formed nm =
      ok (decide (2 ≤ nm.length ∧ nm.length ≤ 64 ∧
      nm.val[0]? = some 47#u8 ∧ nm.val[1]? ≠ some 46#u8 ∧
      ∀ b ∈ nm.val.drop 1, NameByte b)) := by
  unfold well_formed
  simp only [core.ops.range.RangeInclusive.new, core.ops.range.RangeInclusive.contains,
    bind_tc_ok]
  obtain ⟨l, hl⟩ := nm
  simp only [core.cmp.impls.PartialOrdUsize.le, liftFun2, Slice.index_usize,
    Slice.getElem?_Usize_eq, core.slice.index.Slice.index,
    core.slice.index.SliceIndexRangeFromUsizeSlice.index, core.slice.Slice.iter,
    core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.all, Slice.len,
    Slice.length, Bool.false_eq_true, ite_false, bind_tc_ok]
  match l with
  | [] => simp
  | [x] => simp
  | x0 :: x1 :: rest =>
    have hd : (Slice.drop ⟨x0 :: x1 :: rest, hl⟩ 1#usize).val = x1 :: rest := by
      simp [Slice.drop]
    obtain ⟨j, hj⟩ := all_is_every () (x1 :: rest) 0
    simp only [List.getElem?_cons_zero, List.getElem?_cons_succ, List.length_cons,
      List.drop_succ_cons]
    by_cases hlen : rest.length + 2 ≤ 64
    · by_cases h0 : x0 = 47#u8
      · by_cases h1 : x1 = 46#u8
        · simp [hlen, h0, h1]
        · have hv : x1.val ≠ 46 := fun e => h1 (UScalar.eq_of_val_eq (by simpa using e))
          simp [hlen, h0, hv, hj]
      · simp [hlen, h0]
    · simp [hlen]

/-- A slash is not a name byte, so an accepted name has exactly one slash, its
    first byte: it names one entry of the data root and nothing below it. -/
theorem accepted_name_has_one_slash (nm : Slice Std.U8)
    (h : syscall.microkernel.data.name_shape.well_formed nm = ok true) :
    ∀ b ∈ nm.val.drop 1, b.val ≠ 47 := by
  rw [well_formed_is_slash_then_name_bytes] at h
  simp only [ok.injEq, decide_eq_true_eq] at h
  intro b hb e
  have := h.2.2.2.2 b hb
  unfold NameByte at this
  omega

/-- `is_user_root` is true of exactly the two bytes `/u`, and never fails. -/
theorem is_user_root_is_exactly_slash_u (nm : Slice Std.U8) :
    ∃ r, syscall.microkernel.data.name_shape.is_user_root nm = ok r ∧
      (r = true ↔ nm.val = [47#u8, 117#u8]) := by
  have hne : ∀ x y : Std.U8, core.cmp.PartialEqU8.ne x y ⦃ b => b ↔ ¬ (x = y) ⦄ := by
    intro x y; simp [core.cmp.impls.PartialEqU8.ne]
  obtain ⟨r, hr, hv⟩ := WP.spec_imp_exists
    (core.slice.cmp.PartialEqSlice.eq_homo_spec core.cmp.PartialEqU8 nm USER_ROOT hne)
  refine ⟨r, by simpa [is_user_root] using hr, ?_⟩
  rw [hv, Slice.eq_iff]
  simp [USER_ROOT, Array.to_slice, Array.make]

#print axioms NonosExtraction.DataNameShape.well_formed_is_slash_then_name_bytes
#print axioms NonosExtraction.DataNameShape.accepted_name_has_one_slash
#print axioms NonosExtraction.DataNameShape.is_user_root_is_exactly_slash_u

end NonosExtraction.DataNameShape
