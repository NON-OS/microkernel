/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Runs the Lean model of Box.lean on the inputs of gen.py and prints what
main.rs prints from the Rust: `lake env lean --run diff/box/Run.lean FILE`.
`sortDedup` is the byte-wise sort and dedup of Vec<Vec<u8>>; a box that
names destinations has a non-empty list (`dlist`), as every one gen.py
writes is valid.
-/
import Formal.Agent.Box

open Formal.Agent.Box

def unhex (s : String) : Bytes :=
  let d (c : Char) : Nat := if c.isDigit then c.toNat - 48 else c.toNat - 87
  let cs := s.toList
  (List.range (cs.length / 2)).map fun i => 16 * d (cs.get! (2 * i)) + d (cs.get! (2 * i + 1))

def hexb (v : Bytes) : String :=
  String.join (v.map fun b => let h := "0123456789abcdef".toList; s!"{h.get! (b / 16)}{h.get! (b % 16)}")

def lexLe : Bytes → Bytes → Bool
  | [], _ => true
  | _ :: _, [] => false
  | a :: as, b :: bs => a < b || (a == b && lexLe as bs)

def dedup : List Bytes → List Bytes
  | a :: b :: t => if a == b then dedup (b :: t) else a :: dedup (b :: t)
  | l => l

def sortDedup (l : List Bytes) : List Bytes := dedup (l.mergeSort lexLe)

def dlist (ns : List Bytes) : Option Bytes := if ns.isEmpty then some [] else some [1]

def presetS : Preset → String
  | .strict => "strict"
  | .offline => "offline"
  | .allow => "allow"
  | .learn => "learn"

def line (l : String) : String :=
  match l.splitOn "\t" with
  | [w, p] =>
    let (word, path) := (unhex w, unhex p)
    let f := if (folder path).isSome then "folder" else "nofolder"
    let b := match parse dlist sortDedup word with
      | none => "refused"
      | some b =>
        let fs := ",".intercalate (b.folders.map hexb)
        s!"{presetS b.preset} {b.mask} {fs} {if b.dests.isEmpty then 0 else 1} {if mayWrite b.folders path then 1 else 0}"
    s!"{f} {b}"
  | _ => "bad input"

def main (args : List String) : IO Unit := do
  let s ← IO.FS.readFile (args.get! 0)
  let o ← IO.getStdout
  for l in s.splitOn "\n" do
    if !l.isEmpty then o.putStrLn (line l)
