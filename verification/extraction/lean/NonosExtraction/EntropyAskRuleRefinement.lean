/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

When the kernel asks the entropy capsule again, on the extracted code of
`src/security/entropy_capsule/client/ask_rule.rs`.

An ask is due exactly when the capsule is alive and entropy is wanted, and
either nothing is outstanding, the outstanding ask was made to an earlier
generation of the capsule, or it has gone unanswered for 2 seconds (the
elapsed time saturating at zero if the clock reads behind the ask). It never
fails.
-/

import NonosExtraction.ModSecurityEntropyCapsuleClientAskRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_security_entropy_capsule_client_ask_rule

set_option linter.hashCommand false

namespace NonosExtraction.EntropyAskRule

open security.entropy_capsule.client.ask_rule

theorem due_is_the_rule (asked : Option Asked) (now gen : Std.U64) (alive wanted : Bool) :
    security.entropy_capsule.client.ask_rule.due asked now gen alive wanted =
      ok (alive && wanted && match asked with
        | none => true
        | some a => decide (a.generation ≠ gen) || decide (2000 ≤ now.val - a.at_ms.val)) := by
  unfold security.entropy_capsule.client.ask_rule.due
  cases alive <;> cases wanted <;> simp only [Bool.false_eq_true, ite_false, ite_true,
    Bool.false_and, Bool.and_false, Bool.true_and]
  cases asked with
  | none => rfl
  | some a =>
    simp only [core.option.Option.is_none_or,
      due.closure.Insts.CoreOpsFunctionFnOnceTupleAskedBool.call_once, lift, bind_tc_ok,
      GIVE_UP_MS]
    by_cases hg : a.generation = gen
    · have hs : (core.num.U64.saturating_sub now a.at_ms).val = now.val - a.at_ms.val := by
        simp only [core.num.U64.saturating_sub, UScalar.saturating_sub, UScalar.val]
        rw [BitVec.toNat_ofNat]
        exact Nat.mod_eq_of_lt (by have := now.bv.isLt; omega)
      simp [hg, UScalar.le_equiv, hs]
    · have hv : a.generation.val ≠ gen.val := fun e => hg (UScalar.eq_of_val_eq e)
      simp [hg, hv]

#print axioms NonosExtraction.EntropyAskRule.due_is_the_rule

end NonosExtraction.EntropyAskRule
