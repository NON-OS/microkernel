/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The agent spend rule, on the extracted code of userland/nonos_allowance
rule.rs, which the keyring runs before it signs any payment an agent asks
for: the payment goes ahead exactly when the owner named its recipient and,
added to what the agent already paid, it stays within the limit of the agent.
Neither an overflow nor a recipient left off the list gets a payment through.

What this does not say: that the table hands the rule the right `spent` and
`limit`. Those are those of the table, checked by allowance_proofs on the host.
-/

import NonosExtraction.AllowanceRule

open Aeneas Aeneas.Std Result
open nonos_x_allowance_rule

set_option linter.hashCommand false

namespace NonosExtraction.AllowanceRule

theorem the_admits_wrapper_is_its_function (n : Bool) (s a l : Std.U128) :
    admits n s a l = rule.admits n s a l := rfl

/-- The keyring pays exactly what the owner allowed: a named recipient, and a
    running total, counted without wrapping, no greater than the limit. -/
theorem admits_iff (n : Bool) (s a l : Std.U128) :
    admits n s a l = ok (.Ok ()) ↔ n = true ∧ s.val + a.val ≤ l.val := by
  rw [the_admits_wrapper_is_its_function]
  unfold rule.admits
  have h := U128.checked_add_bv_spec s a
  by_cases hn : n = true
  · subst hn
    simp only [ite_true, lift, bind_tc_ok, true_and]
    split at h
    · rename_i z hz
      rw [hz]
      simp only
      obtain ⟨-, hv, -⟩ := h
      split <;> simp_all
    · rename_i hz
      rw [hz]
      have hl : l.val ≤ U128.max := by scalar_tac
      constructor
      · intro hok; simp at hok
      · intro hle; omega
  · simp [hn]

/-- What a refusal means: never a payment past the limit or to a stranger. -/
theorem admits_refuses_overspend (n : Bool) (s a l : Std.U128) (h : l.val < s.val + a.val) :
    admits n s a l ≠ ok (.Ok ()) := by
  rw [Ne, admits_iff]; omega

#print axioms NonosExtraction.AllowanceRule.admits_iff
#print axioms NonosExtraction.AllowanceRule.admits_refuses_overspend

end NonosExtraction.AllowanceRule
