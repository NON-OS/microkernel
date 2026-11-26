/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Every theorem declared under `Nonos`, read from the built environment rather
than listed by hand, with its axiom closure printed in the format
`#print axioms` uses. AxiomProfile.lean names the flagship theorems and its
output is what the corpus root hashes; this census covers the rest, so no
theorem escapes the axiom check by being left off a list (NKA-2026-014).
check_axiom_profile.py --census reads its output. It is not hashed into the
root, so the root is unchanged by it.
-/

import Lean
import Nonos

open Lean Elab Command

#eval show CommandElabM Unit from do
  let env ← getEnv
  let mut names : Array Name := #[]
  for (n, ci) in env.constants.toList do
    if (`Nonos).isPrefixOf n && !n.isInternalDetail then
      if let .thmInfo _ := ci then
        names := names.push n
  let sorted := names.qsort (fun a b => a.toString < b.toString)
  for n in sorted do
    let axs ← liftCoreM (Lean.collectAxioms n)
    if axs.isEmpty then
      IO.println s!"'{n}' does not depend on any axioms"
    else
      let list := ", ".intercalate (axs.toList.map toString)
      IO.println s!"'{n}' depends on axioms: [{list}]"
