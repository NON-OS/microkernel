/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`no_sorry tac` runs `tac`, requires it to close the goal, and fails if the
proof it built contains `sorry`. Aeneas's `step*` inserts a `sorry` of its
own when it cannot finish a goal and reports only a warning, so without this
a `first | ... | ...` chain would stop at an alternative that did not prove
anything. The axiom check on every generated theorem stays as the final gate.
-/
import Lean
open Lean Elab Tactic Meta

elab "no_sorry " t:tacticSeq : tactic => do
  let g ← getMainGoal
  evalTactic t
  unless (← getGoals).isEmpty do
    throwError "no_sorry: goals remain"
  let pf ← instantiateMVars (mkMVar g)
  if pf.hasSorry then
    throwError "no_sorry: the proof contains sorry"
