/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Runs the Lean definitions of Grant.lean and Recall.lean on the inputs of
gen.py and prints what main.rs prints from the Rust (`check` included):
`lake env lean --run diff/grant/Run.lean FILE`. `Grants::new` (sort, drop
repeats) is applied here to the parent and asked labels, as the model takes
grant sets already sorted.
-/
import Formal.Thought.Recall

open Formal.Thought.Grant

def nums (s : String) : List Nat := (s.splitOn ",").filter (· ≠ "") |>.map String.toNat!

def sortDedup (l : List Nat) : List Nat :=
  (l.foldl (fun acc x => if acc.contains x then acc else x :: acc) []).mergeSort (· ≤ ·)

def join (l : List Nat) : String := ",".intercalate (l.map toString)

def line (s : String) : String :=
  match s.splitOn ";" with
  | [p, t, n, a, u, m, st] =>
    let gp : Grants := ⟨sortDedup (nums p), t.toNat!, n == "1"⟩
    let ga : Grants := ⟨sortDedup (nums a), u.toNat!, m == "1"⟩
    let g := narrow gp ga
    let r := recall g (nums st)
    let asks := (nums st).foldr (fun l acc => Request.openL l :: Request.recall l :: acc) [] ++
      ([0, 1, 31, 63, 64, 255].map Request.tool) ++ [Request.network]
    let bits := String.mk (asks.map fun q => if check g q then '1' else '0')
    s!"{join g.labels};{g.tools};{if g.network then 1 else 0};{join r.1};{r.2};{bits};{if check ⟨[], 0, false⟩ .network then 0 else 1}"
  | _ => "bad input"

def main (args : List String) : IO Unit := do
  let s ← IO.FS.readFile (args.get! 0)
  let o ← IO.getStdout
  for l in s.splitOn "\n" do
    if !l.trim.isEmpty then o.putStrLn (line l.trim)
