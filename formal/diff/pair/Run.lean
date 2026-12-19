/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Runs the pairing machines of Formal/Mesh/Pair.lean on the trace the
pair_trace example of userland/tide_mesh writes, and prints what that
example printed from shows.rs and types.rs: `lake env lean --run
diff/pair/Run.lean FILE`. An `a` line starts an attempt with the two codes,
an `f` line says which commitment an opening opens, and an `s` or `t`
line is a message to that machine.
-/
import Formal.Mesh.Pair

open Formal.Mesh

def crypto (code : String) (facts : List (Char × Nat × Nat × Nat × Nat)) : Crypto Nat Nat where
  code r := (code.toList.getD r '0').toNat - '0'.toNat
  mine _ := 0
  nonce _ := 0
  proved side r d n c :=
    facts.contains ((match side with | .shows => 's' | .types => 't'), r, d, n, c)

def said : Except Refusal (Step Nat Nat) → String
  | .error .order => "e o"
  | .error .code => "e c"
  | .error _ => "e ?"
  | .ok st =>
    let say := match st.say with
      | some .reply => "2 0"
      | some (.commit r _) => s!"3 {r}"
      | some (.opening r _) => s!"4 {r}"
      | some _ => "?"
      | none => "-"
    s!"k {say}" ++ if st.pair then " p" else ""

def heard : List String → Msg Nat Nat
  | ["h"] => .hello
  | ["r"] => .reply
  | ["c", r, c] => .commit r.toNat! c.toNat!
  | ["o", r, n] => .opening r.toNat! n.toNat!
  | _ => .other

def main (args : List String) : IO Unit := do
  let s ← IO.FS.readFile (args.get! 0)
  let o ← IO.getStdout
  let mut codes := ("", "")
  let mut facts : List (Char × Nat × Nat × Nat × Nat) := []
  let mut shows : Machine Nat := init
  let mut types : Machine Nat := init
  for l in s.splitOn "\n" do
    match l.splitOn " " with
    | ["a", cs, ct] => codes := (cs, ct); facts := []; shows := init; types := init
    | ["f", side, r, d, n, c] =>
      facts := (side.get 0, r.toNat!, d.toNat!, n.toNat!, c.toNat!) :: facts
    | "s" :: m =>
      let (m', r) := step (showsTurn (crypto codes.1 facts)) shows (heard m)
      shows := m'
      o.putStrLn (said r)
    | "t" :: m =>
      let (m', r) := step (typesTurn (crypto codes.2 facts)) types (heard m)
      types := m'
      o.putStrLn (said r)
    | _ => pure ()
