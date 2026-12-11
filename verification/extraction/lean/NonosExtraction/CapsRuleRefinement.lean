/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The decisions of the capability core, on the extracted code of
`src/process/caps/rule.rs`.

`process::caps::grant`, `revoke` and `join_group` reach `reissue`, which gives
every member of the thread group `new_set`, and for a revoke advances each
the epoch of the member through `epoch::advance`, which is `next_epoch` under a
compare-and-swap. The theorems:

- a grant adds exactly its mask; a revoke clears exactly its mask and so never
  leaves a bit the group did not hold; a set replaces;
- only a revoke advances the epoch;
- the epoch strictly increases, and at the top it is refused rather than
  wrapped, so a token minted before a revoke never compares current again.

None of them fails. This is the first part of the capability core moved out
of the locked shell (`process/caps/mod.rs`); the shell atomics, minting and
publishing are not covered.
-/

import NonosExtraction.ModProcessCapsRule.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_process_caps_rule

set_option linter.hashCommand false

namespace NonosExtraction.CapsRule

open process.caps.rule

theorem grant_adds_exactly (from1 mask : Std.U64) (i : Nat) :
    ∃ r, process.caps.rule.new_set from1 (.Grant mask) = ok r ∧
      r.val.testBit i = (from1.val.testBit i || mask.val.testBit i) := by
  refine ⟨from1 ||| mask, rfl, ?_⟩
  rw [UScalar.val_or, Nat.testBit_or]

theorem revoke_clears_exactly (from1 mask : Std.U64) (i : Nat) :
    ∃ r, process.caps.rule.new_set from1 (.Revoke mask) = ok r ∧
      r.val.testBit i = (from1.val.testBit i && !mask.val.testBit i) := by
  refine ⟨from1 &&& ~~~mask, by simp [process.caps.rule.new_set, lift], ?_⟩
  rw [UScalar.val_and, Nat.testBit_and, Bits.testBit_val_not]
  by_cases hi : i < 64
  · simp [hi, UScalarTy.numBits]
  · rw [Bits.testBit_val_high from1 i (by simp [UScalarTy.numBits]; omega)]
    simp

/-- A revoke never adds authority: every bit after it was held before. -/
theorem revoke_within (from1 mask : Std.U64) :
    ∃ r, process.caps.rule.new_set from1 (.Revoke mask) = ok r ∧
      ∀ i, r.val.testBit i = true → from1.val.testBit i = true := by
  obtain ⟨r, hr, -⟩ := revoke_clears_exactly from1 mask 0
  refine ⟨r, hr, fun i hi => ?_⟩
  obtain ⟨r', hr', hb⟩ := revoke_clears_exactly from1 mask i
  rw [hr] at hr'; cases hr'
  rw [hb] at hi
  simp_all

theorem set_replaces (from1 bits : Std.U64) :
    process.caps.rule.new_set from1 (.Set bits) = ok bits := rfl

theorem only_revoke_advances (c : Change) :
    process.caps.rule.advances_epoch c =
      ok (match c with | .Revoke _ => true | _ => false) := by
  cases c <;> rfl

/-- The next epoch is one more, and at the top there is none. -/
theorem next_epoch_increases_or_refuses (seen : Std.U64) :
    ∃ r, process.caps.rule.next_epoch seen = ok r ∧
      (r = none ↔ seen.val = 2 ^ 64 - 1) ∧ ∀ e, r = some e → e.val = seen.val + 1 := by
  refine ⟨U64.checked_add seen 1#u64, rfl, ?_, ?_⟩
  · have h := U64.checked_add_bv_spec seen 1#u64
    cases hc : U64.checked_add seen 1#u64 with
    | none =>
      rw [hc] at h
      simp only [true_iff]
      have hb : seen.val < 2 ^ 64 := seen.bv.isLt
      rw [U64.max_eq] at h
      simp only [show (1#u64 : Std.U64).val = 1 from rfl] at h
      omega
    | some e =>
      rw [hc] at h
      simp only [reduceCtorEq, false_iff]
      obtain ⟨h1, -, -⟩ := h
      rw [U64.max_eq] at h1
      simp only [show (1#u64 : Std.U64).val = 1 from rfl] at h1
      omega
  · intro e he
    have h := U64.checked_add_bv_spec seen 1#u64
    rw [he] at h
    obtain ⟨-, h2, -⟩ := h
    simpa using h2

#print axioms NonosExtraction.CapsRule.grant_adds_exactly
#print axioms NonosExtraction.CapsRule.revoke_clears_exactly
#print axioms NonosExtraction.CapsRule.revoke_within
#print axioms NonosExtraction.CapsRule.set_replaces
#print axioms NonosExtraction.CapsRule.only_revoke_advances
#print axioms NonosExtraction.CapsRule.next_epoch_increases_or_refuses

/-- **An exhausted member holds nothing.** A revoke whose member epoch cannot
    advance gives that member an empty token. -/
theorem exhausted_holds_nothing (set current mask : Std.U64) :
    ∃ i, process.caps.rule.issue set (.Revoke mask) current none = ok i ∧
      i.held = 0#u64 ∧ i.exhausted = true := ⟨_, rfl, rfl, rfl⟩

/-- A member never holds more than the new set of the group, and a revoke binds
    the advanced epoch. -/
theorem issue_within_set (set current : Std.U64) (c : process.caps.rule.Change)
    (adv : Option Std.U64) :
    ∃ i, process.caps.rule.issue set c current adv = ok i ∧
      (i.held = set ∨ i.held = 0#u64) ∧
      (∀ e, (∃ m, c = .Revoke m) → adv = some e → i.epoch = e) ∧
      ((∀ m, c ≠ .Revoke m) → i.epoch = current) := by
  cases c <;> cases adv <;>
    simp [process.caps.rule.issue, process.caps.rule.advances_epoch]

#print axioms NonosExtraction.CapsRule.exhausted_holds_nothing
#print axioms NonosExtraction.CapsRule.issue_within_set

end NonosExtraction.CapsRule
