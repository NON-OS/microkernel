/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What the token cells of a thread end with after a capability change, on the
extracted code of `src/process/caps/rule.rs`.

`reissue` mints each member of the group a new token and then does what
`fate` says with it: publish the new token, withdraw the old one, or leave the
old one. The theorems: a minted token is always published; a revoke never
leaves the old token standing, whether or not minting worked; and only a grant
or set that could not mint keeps the old token, which held no more than the
group did before the change was asked for.

With `revoke_within` and `issue_within_set` in CapsRuleRefinement this closes
the revoke path: after a revoke, a member holds a token for the reduced set,
an empty token, or none at all.
-/

import NonosExtraction.ModProcessCapsRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_process_caps_rule

set_option linter.hashCommand false

namespace NonosExtraction.CapsFate

open process.caps.rule

/-- A minted token is published. -/
theorem minted_is_published (c : Change) :
    process.caps.rule.fate c true = ok .Publish := rfl

/-- **A revoke never keeps the old token.** Minted, the new token replaces it;
    not minted, it is withdrawn. -/
theorem revoke_never_keeps (mask : Std.U64) (minted : Bool) :
    process.caps.rule.fate (.Revoke mask) minted =
      ok (if minted then .Publish else .Withdraw) := by
  cases minted <;> rfl

/-- The old token stands only when a grant or a set could not mint. -/
theorem keep_only_unminted_grant_or_set (c : Change) (minted : Bool) :
    process.caps.rule.fate c minted = ok .Keep ↔
      minted = false ∧ ∀ m, c ≠ .Revoke m := by
  cases c <;> cases minted <;> simp [process.caps.rule.fate, process.caps.rule.advances_epoch]

#print axioms NonosExtraction.CapsFate.minted_is_published
#print axioms NonosExtraction.CapsFate.revoke_never_keeps
#print axioms NonosExtraction.CapsFate.keep_only_unminted_grant_or_set

end NonosExtraction.CapsFate
