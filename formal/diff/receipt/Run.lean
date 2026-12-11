/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Runs the Lean model of Chain.lean on the inputs of gen.py and prints what
main.rs prints from the Rust: `lake env lean --run diff/receipt/Run.lean
FILE`. `H` is the stand-in of blake3.rs, the same 32-lane rolling sum.
-/
import Formal.Receipt.Chain

open Formal.Receipt

def unhex (s : String) : Bytes :=
  let d (c : Char) : Nat := if c.isDigit then c.toNat - 48 else c.toNat - 87
  let cs := s.toList
  (List.range (cs.length / 2)).map fun i => 16 * d (cs.get! (2 * i)) + d (cs.get! (2 * i + 1))

def hexb (v : Bytes) : String :=
  String.join (v.map fun b => let h := "0123456789abcdef".toList; s!"{h.get! (b / 16)}{h.get! (b % 16)}")

def H (bs : Bytes) : Bytes :=
  (List.range 32).map fun i => (bs.foldl (fun s b => (s * 257 + b + 1) % 1000003) (i + 1)) % 256

def line (l : String) : String :=
  match split (unhex l) with
  | none => "refused"
  | some f =>
    let ls := ",".intercalate (f.links.map fun p => s!"{hexb p.1}.{p.2.length}")
    s!"{hexb f.header} {ls} {f.rest.length} {",".intercalate ((chainOf H f).map hexb)}"

def main (args : List String) : IO Unit := do
  let s ← IO.FS.readFile (args.get! 0)
  let o ← IO.getStdout
  let ls := s.splitOn "\n"
  -- every line, an empty one too (a receipt cut to nothing), but the one
  -- after the last newline
  for l in ls.take (ls.length - 1) do
    o.putStrLn (line l)
