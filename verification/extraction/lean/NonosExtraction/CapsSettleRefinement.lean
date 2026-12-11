/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What a change to a thread group reports, on the extracted code of
`src/process/caps/rule.rs`.

`reissue` walks the members of the group in order and, after each, folds whether
its epoch was exhausted and whether its token was minted into the outcome with
`settle`, starting from success. `settleAll` is that fold. The theorems:

- one step: an exhausted epoch is reported whatever came before; a minted
  member leaves the outcome as it was; a failed mint turns success into
  `Unsigned` and leaves a refusal as it was;
- the whole walk: a change reports `EpochExhausted` exactly when some member
  epoch was exhausted, otherwise `Unsigned` exactly when some mint failed,
  otherwise success. So a revoke that left any member holding nothing is never
  reported as a success or as a mere signing failure.

The walk itself, with its atomics and minting, is in `reissue.rs` and is not
extracted; the fold here is the order it calls `settle` in.
-/

import NonosExtraction.ModProcessCapsRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_process_caps_rule

set_option linter.hashCommand false

namespace NonosExtraction.CapsSettle

abbrev Outcome := core.result.Result Unit process.caps.rule.Refusal

/-- A failed mint: success becomes `Unsigned`, a refusal stays. -/
def downgrade : Outcome → Outcome
  | .Ok _ => .Err .Unsigned
  | .Err r => .Err r

/-- `reissue` walk: `settle` after each member, in order. -/
def settleAll : Outcome → List (Bool × Bool) → Result Outcome
  | s, [] => ok s
  | s, (e, m) :: t => do
    let s1 ← process.caps.rule.settle s e m
    settleAll s1 t

/-- **One member.** -/
theorem settle_is_the_rule (s : Outcome) (exhausted minted : Bool) :
    process.caps.rule.settle s exhausted minted =
      ok (if exhausted then .Err .EpochExhausted else if minted then s else downgrade s) := by
  cases exhausted <;> cases minted <;> cases s <;> simp [process.caps.rule.settle, downgrade]

/-- The epoch of Some member was exhausted. -/
def anyExhausted : List (Bool × Bool) → Bool
  | [] => false
  | (e, _) :: t => e || anyExhausted t

/-- The token of every member was minted. -/
def allMinted : List (Bool × Bool) → Bool
  | [] => true
  | (_, m) :: t => m && allMinted t

private theorem walk (l : List (Bool × Bool)) : ∀ s : Outcome,
    settleAll s l = ok (if anyExhausted l then .Err .EpochExhausted
      else if allMinted l then s else downgrade s) := by
  induction l with
  | nil => intro s; rfl
  | cons hd t ih =>
    intro s
    obtain ⟨e, m⟩ := hd
    simp only [settleAll, settle_is_the_rule, bind_tc_ok, ih, anyExhausted, allMinted]
    by_cases ha : anyExhausted t = true <;> by_cases hb : allMinted t = true <;>
      cases e <;> cases m <;> rcases s with ⟨⟨⟩⟩ | r <;> simp [ha, hb, downgrade]

/-- **The whole group.** From success, a change reports `EpochExhausted` when
    the epoch of some member was exhausted, otherwise `Unsigned` when some mint
    failed, otherwise success. -/
theorem settle_all_reports (l : List (Bool × Bool)) :
    settleAll (.Ok ()) l = ok (if anyExhausted l then .Err .EpochExhausted
      else if allMinted l then .Ok () else .Err .Unsigned) := by
  rw [walk]; rfl

private theorem any_of_mem (l : List (Bool × Bool)) (m : Bool) (h : (true, m) ∈ l) :
    anyExhausted l = true := by
  induction l with
  | nil => cases h
  | cons hd t ih =>
    obtain ⟨e, m'⟩ := hd
    rcases List.mem_cons.1 h with h | h
    · cases h; rfl
    · simp [anyExhausted, ih h]

/-- A walk that exhausted any member never reports success. -/
theorem exhausted_is_reported (l : List (Bool × Bool)) (m : Bool) (h : (true, m) ∈ l) :
    settleAll (.Ok ()) l = ok (.Err .EpochExhausted) := by
  rw [settle_all_reports, any_of_mem l m h]; rfl

#print axioms NonosExtraction.CapsSettle.settle_is_the_rule
#print axioms NonosExtraction.CapsSettle.settle_all_reports
#print axioms NonosExtraction.CapsSettle.exhausted_is_reported

end NonosExtraction.CapsSettle
