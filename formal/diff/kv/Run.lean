/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Runs the Lean model of Kv.lean on the call sequences of gen.py and prints
what main.rs prints from the Rust: `lake env lean --run diff/kv/Run.lean
FILE`. The free list is printed in Vec order, the reverse of the model. A
line led by `q` is quiet, as in main.rs. After each call the share counts
are read back into an array (`compact`), equal on every page of the pool,
so long sequences do not stack closures.
-/
import Formal.Thought.KvInv

open Formal.Thought.Kv

def join (l : List Nat) : String := ",".intercalate (l.map toString)

def render (s : St) : String :=
  s!"{join ((List.range s.n).map (shares s))}|{join s.free.reverse}|{s.free.length}|{"/".intercalate (s.ts.map join)}"

def errS : Err → String
  | .full => "full"
  | .shared => "shared"
  | .past => "past"
  | .noThought => "nothought"

def step (s : St) (op : String) : St × String :=
  let c := op.take 1
  let rest := op.drop 1
  if c == "s" then (spawn s, "ok")
  else if c == "f" then
    match fork s rest.toNat! with
    | .ok s' => (s', "ok")
    | .error e => (s, errS e)
  else if c == "w" then
    match rest.splitOn "." with
    | [j, i] =>
      match write s j.toNat! i.toNat! with
      | .ok (s', .inPlace p) => (s', s!"in{p}")
      | .ok (s', .copy a b) => (s', s!"cp{a}.{b}")
      | .error e => (s, errS e)
    | _ => (s, "bad")
  else if c == "a" then
    match append s rest.toNat! with
    | .ok (s', q) => (s', s!"ap{q}")
    | .error e => (s, errS e)
  else
    match release s rest.toNat! with
    | .ok s' => (s', "ok")
    | .error e => (s, errS e)

def compact (s : St) : St :=
  let a := ((List.range s.n).map s.refs).toArray
  { s with refs := fun p => a.getD p 0 }

def line (l0 : String) : String :=
  let quiet := l0.startsWith "q"
  let l := if quiet then l0.drop 1 else l0
  match l.splitOn ";" with
  | [n, ops] =>
    let r := (ops.splitOn " ").filter (· ≠ "") |>.foldl (fun (acc : St × List String) op =>
      let (s', res) := step acc.1 op
      let s' := compact s'
      (s', (if quiet then res else s!"{res} {render s'}") :: acc.2)) (init n.toNat!, [])
    if quiet then s!"{" ; ".intercalate (r.2.take 2).reverse} {render r.1}"
    else " ; ".intercalate r.2.reverse
  | _ => "bad input"

def main (args : List String) : IO Unit := do
  let s ← IO.FS.readFile (args.get! 0)
  let o ← IO.getStdout
  for l in s.splitOn "\n" do
    if !l.trim.isEmpty then o.putStrLn (line l.trim)
