/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Runs the Lean model of Formal/Review/Frame.lean on the inputs of gen.py and
prints what main.rs prints from frame.rs: `lake env lean --run
diff/review/Run.lean FILE`.
-/
import Formal.Review.Frame

open Formal.Review

def unhex (s : String) : Bytes :=
  let d (c : Char) : Nat := if c.isDigit then c.toNat - 48 else c.toNat - 87
  let cs := s.toList
  (List.range (cs.length / 2)).map fun i => 16 * d (cs.get! (2 * i)) + d (cs.get! (2 * i + 1))

def hexb (v : Bytes) : String :=
  String.join (v.map fun b => let h := "0123456789abcdef".toList; s!"{h.get! (b / 16)}{h.get! (b % 16)}")

def said : Refused → String
  | .length => "length" | .magic => "magic" | .version => "version"
  | .reserved => "reserved" | .listing => "listing" | .text => "text"

def line (l : String) : String :=
  match frame (unhex l) with
  | .error why => s!"refused {said why}"
  | .ok p => s!"{hexb p.head} {hexb p.listing} {hexb p.text} {hexb p.sig}"

def main (args : List String) : IO Unit := do
  let s ← IO.FS.readFile (args.get! 0)
  let o ← IO.getStdout
  let ls := s.splitOn "\n"
  for l in ls.take (ls.length - 1) do
    o.putStrLn (line l)
