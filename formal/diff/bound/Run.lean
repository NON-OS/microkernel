/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Runs the Lean model of Formal/Agora/Bound.lean on the takes of gen.py and
prints what main.rs prints from bound.rs: `lake env lean --run
diff/bound/Run.lean FILE`.
-/
import Formal.Agora.Bound

open Formal.Agora

def main (args : List String) : IO Unit := do
  let s ← IO.FS.readFile (args.get! 0)
  let o ← IO.getStdout
  let ls := s.splitOn "\n"
  let mut b : Bound Nat := ⟨0, 0, fun _ => 0⟩
  for l in ls.take (ls.length - 1) do
    let w := l.splitOn " "
    let r := b.take (w.get! 0).toNat! (w.get! 1).toNat!
    b := r.1
    o.putStrLn (if r.2 then "1" else "0")
