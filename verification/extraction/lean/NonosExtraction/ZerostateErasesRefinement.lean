/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What a store write may do before keeping is on, on the extracted code of
`src/security/zerostate/keep_rule.rs`.

Until the choice of the person to keep is armed, the store accepts a write only
when `may_write` holds, and unarmed that is `erases_only`. The theorems:

- `erases_only old new` is true exactly when the two are the same length and
  every byte of `new` equals the byte of `old` at its place or is zero. So
  unarmed a write can wipe a kept record but write nothing new.
- `may_write` is true when armed, and otherwise is `erases_only`.

`Zip::all` is the definition in `NonosExtraction.Std.External`, built on
Aeneas `loop`; both never fail here.
-/

import NonosExtraction.ModSecurityZerostateKeepRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_security_zerostate_keep_rule

set_option linter.hashCommand false

namespace NonosExtraction.ZerostateErases

open security.zerostate.keep_rule

/-- A byte of the new write may stand where the old one was. -/
def Keeps (o n : Std.U8) : Prop := n = o ∨ n = 0#u8

instance (o n : Std.U8) : Decidable (Keeps o n) := by unfold Keeps; infer_instance

private theorem closure_keeps (c : erases_only.closure) (o n : Std.U8) :
    erases_only.closure.Insts.CoreOpsFunctionFnMutTuplePairSharedU8SharedU8Bool.call_mut c (o, n) =
      ok (decide (Keeps o n), c) := by
  simp only [erases_only.closure.Insts.CoreOpsFunctionFnMutTuplePairSharedU8SharedU8Bool.call_mut,
    lift, bind_tc_ok, Keeps]
  by_cases h : n = o <;> simp [h, core.cmp.impls.PartialEqU8.eq]

private abbrev zall := @core.iter.adapters.zip.Zip.Insts.CoreIterTraitsIteratorIteratorPair.all
  (core.slice.iter.Iter Std.U8) (core.slice.iter.Iter Std.U8) erases_only.closure Std.U8 Std.U8
  (core.iter.traits.iterator.IteratorSliceIter Std.U8)
  (core.iter.traits.iterator.IteratorSliceIter Std.U8)
  erases_only.closure.Insts.CoreOpsFunctionFnMutTuplePairSharedU8SharedU8Bool

private theorem zall_end (old new : Slice Std.U8) (c : erases_only.closure) (n : Nat)
    (hn : n = old.val.length) :
    zall ⟨⟨old, n⟩, ⟨new, n⟩⟩ c = ok (true, ⟨⟨old, n⟩, ⟨new, n⟩⟩) := by
  subst hn
  unfold zall core.iter.adapters.zip.Zip.Insts.CoreIterTraitsIteratorIteratorPair.all
  rw [loop]
  simp [core.iter.traits.iterator.IteratorSliceIter, core.slice.iter.IteratorSliceIter.next,
    Slice.len]

private theorem zall_step (old new : Slice Std.U8) (c : erases_only.closure) (i : Nat)
    (hlt : i < old.val.length) (hlt' : i < new.val.length) :
    zall ⟨⟨old, i⟩, ⟨new, i⟩⟩ c =
      if Keeps old.val[i] new.val[i] then zall ⟨⟨old, i + 1⟩, ⟨new, i + 1⟩⟩ c
      else ok (false, ⟨⟨old, i + 1⟩, ⟨new, i + 1⟩⟩) := by
  have e1 : (old[i]'hlt : Std.U8) = old.val[i] := rfl
  have e2 : (new[i]'hlt' : Std.U8) = new.val[i] := rfl
  unfold zall core.iter.adapters.zip.Zip.Insts.CoreIterTraitsIteratorIteratorPair.all
  conv_lhs => rw [loop]
  by_cases hk : Keeps old.val[i] new.val[i]
  · simp [core.slice.iter.IteratorSliceIter.next, Slice.len, hlt, hlt', closure_keeps, hk]
    rw [if_pos (by exact hk)]
  · simp [core.slice.iter.IteratorSliceIter.next, Slice.len, hlt, hlt', closure_keeps, hk]
    rw [if_neg (by exact hk)]

/-- From place `i` on, the zipped walk answers whether every pair keeps. -/
private theorem walk (old new : Slice Std.U8) (hl : old.val.length = new.val.length) :
    ∀ k i (c : erases_only.closure), old.val.length - i = k → i ≤ old.val.length →
      ∃ z, zall ⟨⟨old, i⟩, ⟨new, i⟩⟩ c =
        ok (decide (∀ p ∈ (old.val.drop i).zip (new.val.drop i), Keeps p.1 p.2), z) := by
  intro k
  induction k with
  | zero =>
    intro i c hk hi
    have hi' : i = old.val.length := by omega
    subst hi'
    refine ⟨⟨⟨old, old.val.length⟩, ⟨new, old.val.length⟩⟩, ?_⟩
    rw [zall_end old new c _ rfl]
    simp
  | succ k ih =>
    intro i c hk hi
    have hlt : i < old.val.length := by omega
    have hlt' : i < new.val.length := by omega
    rw [zall_step old new c i hlt hlt', List.drop_eq_getElem_cons hlt,
      List.drop_eq_getElem_cons hlt']
    by_cases hk' : Keeps old.val[i] new.val[i]
    · obtain ⟨z, hz⟩ := ih (i + 1) c (by omega) (by omega)
      exact ⟨z, by rw [if_pos hk', hz]; simp [hk']⟩
    · exact ⟨⟨⟨old, i + 1⟩, ⟨new, i + 1⟩⟩, by rw [if_neg hk']; simp [hk']⟩

/-- **Unarmed, a write may only erase.** -/
theorem erases_only_is_erasure (old new : Slice Std.U8) :
    security.zerostate.keep_rule.erases_only old new = ok (decide (old.val.length = new.val.length ∧
      ∀ p ∈ old.val.zip new.val, Keeps p.1 p.2)) := by
  unfold erases_only
  by_cases hl : old.val.length = new.val.length
  · have hlen : Slice.len old = Slice.len new := by
      apply UScalar.eq_of_val_eq; simpa [Slice.len] using hl
    obtain ⟨z, hz⟩ := walk old new hl (old.val.length - 0) 0 () rfl (Nat.zero_le _)
    simp only [List.drop_zero] at hz
    simp only [hlen, if_true, core.slice.Slice.iter, bind_tc_ok,
      core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorShared.zip,
      SharedSlice.Insts.CoreIterTraitsCollectIntoIteratorSharedIter.into_iter]
    rw [show core.iter.adapters.zip.Zip.Insts.CoreIterTraitsIteratorIteratorPair.all
        (core.iter.traits.iterator.IteratorSliceIter Std.U8)
        (core.iter.traits.iterator.IteratorSliceIter Std.U8)
        erases_only.closure.Insts.CoreOpsFunctionFnMutTuplePairSharedU8SharedU8Bool
        ⟨⟨old, 0⟩, ⟨new, 0⟩⟩ () = _ from hz]
    simp [hl]
  · have hlen : Slice.len old ≠ Slice.len new := fun e => hl (by
      have := congrArg UScalar.val e; simpa [Slice.len] using this)
    simp [hlen, hl]

/-- Armed, anything; unarmed, only an erasure. -/
theorem may_write_is_rule (armed : Bool) (old new : Slice Std.U8) :
    security.zerostate.keep_rule.may_write armed old new =
      if armed then ok true else security.zerostate.keep_rule.erases_only old new := by
  cases armed <;> rfl

#print axioms NonosExtraction.ZerostateErases.erases_only_is_erasure
#print axioms NonosExtraction.ZerostateErases.may_write_is_rule

end NonosExtraction.ZerostateErases
