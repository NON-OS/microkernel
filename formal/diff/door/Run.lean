/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Runs the door of Formal/Mesh/Door.lean on the packets of gen.py and prints
what main.rs prints from link.rs: `lake env lean --run diff/door/Run.lean
FILE`.
-/
import Formal.Mesh.Door

open Formal.Mesh

def main (args : List String) : IO Unit := do
  let s ← IO.FS.readFile (args.get! 0)
  let o ← IO.getStdout
  let ls := s.splitOn "\n"
  let mut door : Door := none
  for l in ls.take (ls.length - 1) do
    let w := (l.splitOn " ").map String.toNat!
    if w.get! 0 = 1 then door := none
    let bytes := (w.drop 2).map Nat.toUInt8
    let src := if bytes.length = 4 then Addr.v4 bytes else Addr.v6 bytes
    match admits door ⟨src, w.get! 1⟩ with
    | .ok d => door := d; o.putStrLn "ok"
    | .error .offLink => o.putStrLn "offlink"
    | .error _ => o.putStrLn "other"
