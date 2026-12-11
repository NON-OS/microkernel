/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Runs the Lean definitions of MlDsaHint.lean and MlDsaVerify.lean on the
inputs of gen.py and prints what guards.c prints from the C:
`lake env lean --run diff/mldsa/Run.lean hint|z FILE`.
-/
import Formal.Crypto.MlDsaVerify

open Formal.Crypto.MlDsaHint Formal.Crypto.MlDsaVerify

def hexb (s : String) : List Nat :=
  let d (c : Char) : Nat := if c.isDigit then c.toNat - 48 else c.toNat - 87
  let cs := s.toList
  (List.range (cs.length / 2)).map fun i => 16 * d (cs.get! (2 * i)) + d (cs.get! (2 * i + 1))

def hintLine (b : List Nat) : String :=
  match rows (b.take 55) (b.drop 55) 0 with
  | none => "0"
  | some r => "1" ++ String.join (r.map fun row => " " ++ String.join (row.map (toString · ++ ",")) ++ "|")

def zLine (b : List Nat) : String := if (zdec b).all chk then "1" else "0"

def main (args : List String) : IO Unit := do
  let f := if args.get! 0 == "hint" then hintLine else zLine
  let s ← IO.FS.readFile (args.get! 1)
  let o ← IO.getStdout
  for l in s.splitOn "\n" do
    if !l.trim.isEmpty then o.putStrLn (f (hexb l.trim))
