/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The developer workbench's decisions, on the extracted code.

`formal/Formal/Workbench.lean` proves its invariants of a model whose steps
call `spawnLabel`, `memberCaps`, `roleWord`, `maySend` and `needsMark`. Those
theorems say something about the kernel only once the kernel's functions are
shown to be those definitions. That is what this file does: each extracted
function, from src/security/workbench/rule, never fails and returns exactly
the model's answer on every input. A theorem of the model whose step uses one
of these then holds of the code that runs.
-/

import NonosExtraction.WorkbenchRule
import NonosExtraction.Bits
import Formal.Workbench

open Aeneas Aeneas.Std Result
open nonos_x_workbench_rule

set_option linter.hashCommand false

namespace NonosExtraction.WorkbenchRule

/-! ### The forwarding functions add nothing -/

theorem the_spawn_label_wrapper_is_its_function (c b l : Option Std.U64) (s : Bool) :
    spawn_label c b l s = rule.label.spawn_label c b l s := rfl

theorem the_member_caps_wrapper_is_its_function (r c g : Std.U64) :
    member_caps r c g = rule.caps.member_caps r c g := rfl

theorem the_role_word_wrapper_is_its_function (w : Bool) (r : Std.U64) :
    role_word w r = rule.caps.role_word w r := rfl

theorem the_may_send_wrapper_is_its_function (s r : Option Std.U64) (a v : Bool) :
    may_send s r a v = rule.send.may_send s r a v := rfl

theorem the_needs_mark_wrapper_is_its_function (o : Option Std.U64) :
    needs_mark o = rule.mark.needs_mark o := rfl

theorem the_trailer_kind_wrapper_is_its_function (t : Slice Std.U8) :
    trailer_kind t = rule.trailer.trailer_kind t := rfl

theorem the_deliverable_wrapper_is_its_function (a b : Std.U64) :
    deliverable a b = rule.send.deliverable a b := rfl

/-! ### The extracted functions are the model's -/

/-- The extracted label, in the model's terms: `none` is a refusal. -/
def asModel : rule.label.SpawnLabel → Option (Option Nat)
  | .Refused => none
  | .Unlabelled => some none
  | .Member w => some (some w.val)

private theorem u64_eq_iff (a b : Std.U64) : a = b ↔ a.val = b.val :=
  ⟨fun h => h ▸ rfl, fun h => UScalar.eq_of_val_eq h⟩

/-- `spawn_label` is `Formal.Workbench.spawnLabel`: the union of the caller's
    and the beneficiary's labels, refused across two workbenches, and a shell
    launch only when neither is a member. -/
theorem spawn_label_is_the_model (c b l : Option Std.U64) (s : Bool) :
    (spawn_label c b l s >>= fun r => ok (asModel r)) =
      ok (Formal.Workbench.spawnLabel (c.map (·.val)) (b.map (·.val)) (l.map (·.val)) s) := by
  cases c with
  | none =>
      cases b with
      | none => cases l <;> cases s <;> rfl
      | some y => cases l <;> cases s <;> rfl
  | some x =>
      cases b with
      | none => cases l <;> cases s <;> rfl
      | some y =>
          by_cases h : x = y
          · subst h
            cases l <;> cases s <;>
              simp [spawn_label, rule.label.spawn_label, asModel, bind_tc_ok,
                Formal.Workbench.spawnLabel, Formal.Workbench.unionLabel]
          · have hv : x.val ≠ y.val := fun e => h (UScalar.eq_of_val_eq e)
            cases l <;> cases s <;>
              simp [spawn_label, rule.label.spawn_label, asModel, bind_tc_ok, h, hv,
                Formal.Workbench.spawnLabel, Formal.Workbench.unionLabel]

/-- The member cut is `Formal.Workbench.memberCaps` on the words' values. -/
theorem member_caps_is_the_model (r c g : Std.U64) :
    ∃ x, member_caps r c g = ok x ∧
      x.val = Formal.Workbench.memberCaps r.val c.val g.val := by
  refine ⟨_, rfl, ?_⟩
  simp [Formal.Workbench.memberCaps, UScalar.val_and, UScalar.val_or]

/-- The bit the role rule strikes is the model's `capWorkbench`. -/
theorem workbench_val : ∃ w, rule.caps.WORKBENCH = ok w ∧ w.val = 2 ^ Formal.Workbench.capWorkbench := by
  refine ⟨_, by simp [rule.caps.WORKBENCH]; rfl, by decide⟩

/-- Outside the workbench role the rule strikes the workbench bit and keeps
    every other bit asked for: the model's `roleWord .other`. -/
theorem role_word_other_is_the_model (r : Std.U64) :
    ∃ x, role_word false r = ok x ∧
      x.val = Formal.Workbench.roleWord .other r.val := by
  obtain ⟨w, hw, hwv⟩ := workbench_val
  refine ⟨r &&& ~~~w, ?_, ?_⟩
  · simp only [role_word, rule.caps.role_word, hw, Bool.false_eq_true, if_false, lift,
      bind_tc_ok]
  · apply Nat.eq_of_testBit_eq
    intro i
    change _ = Formal.has (Formal.excess r.val
      (Formal.Workbench.bit Formal.Workbench.capWorkbench)) i
    rw [Formal.has_excess, Formal.Workbench.has_bit, UScalar.val_and, Nat.testBit_and,
      Bits.testBit_val_not, hwv, Nat.testBit_two_pow]
    unfold Formal.has
    by_cases hi : i < 64
    · simp [hi, UScalarTy.numBits]
    · have := Bits.testBit_val_high r i (by simp [UScalarTy.numBits]; omega)
      simp [hi, this, UScalarTy.numBits]

/-- In the workbench role the word is the role's own, the model's
    `wbRoleCaps`: CoreExec, IPC, Memory, ForeignExec and Workbench. -/
theorem role_word_workbench_is_the_model (r : Std.U64) :
    ∃ x, role_word true r = ok x ∧
      x.val = Formal.Workbench.roleWord .appLinuxWorkbench r.val := by
  refine ⟨_, by simp [role_word, rule.caps.role_word, rule.caps.WB_ROLE_CAPS,
    rule.caps.CORE_EXEC, rule.caps.IPC, rule.caps.MEMORY, rule.caps.FOREIGN_EXEC,
    rule.caps.WORKBENCH]; rfl, ?_⟩
  simp only [Formal.Workbench.roleWord]
  decide

/-- Nothing reaches a revoked workbench, and a member reaches only its own
    workbench or an endpoint on its list: the model's `send` precondition,
    with the allowlist lookup done outside, as the kernel does it. -/
theorem may_send_is_the_model (s r : Option Std.U64) (q : Nat)
    (allow : Formal.Workbench.WbId → List Formal.Workbench.Pid) (v : Bool) :
    may_send s r (match s with | some b => (allow b.val).contains q | none => false) v =
      ok (!v && Formal.Workbench.maySend (s.map (·.val)) (r.map (·.val)) q allow) := by
  cases v with
  | true => cases s <;> rfl
  | false =>
      cases s with
      | none => rfl
      | some x =>
          cases r with
          | none => simp [may_send, rule.send.may_send, Formal.Workbench.maySend]
          | some y =>
              by_cases h : y = x
              · subst h
                simp [may_send, rule.send.may_send, Formal.Workbench.maySend]
              · have hv : y.val ≠ x.val := fun e => h (UScalar.eq_of_val_eq e)
                simp [may_send, rule.send.may_send, Formal.Workbench.maySend, h, hv]

/-- The mark follows the label: `Formal.Workbench.needsMark`. -/
theorem needs_mark_is_the_model (o : Option Std.U64) :
    needs_mark o = ok (Formal.Workbench.needsMark (o.map (·.val))) := by
  cases o <;> rfl

/-- A queued message is taken only under its sender's current generation. -/
theorem deliverable_iff (a b : Std.U64) : deliverable a b = ok (decide (a = b)) := rfl

/-- A trailer shorter than the magic is never read as a workbench tag, so no
    truncated prefix of one can reach the workbench path or be mistaken for it. -/
theorem short_trailer_is_other (t : Slice Std.U8) (h : t.length < 8) :
    trailer_kind t = ok .Other := by
  have : Slice.len t < 8#usize := by
    simp only [Slice.len, UScalar.lt_equiv]; simpa using h
  simp [trailer_kind, rule.trailer.trailer_kind, this]

/-! ### Axiom profile -/

#print axioms spawn_label_is_the_model
#print axioms member_caps_is_the_model
#print axioms role_word_other_is_the_model
#print axioms role_word_workbench_is_the_model
#print axioms may_send_is_the_model
#print axioms needs_mark_is_the_model
#print axioms short_trailer_is_other

end NonosExtraction.WorkbenchRule
