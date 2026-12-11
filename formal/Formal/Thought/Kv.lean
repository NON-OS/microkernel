/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The page rule of a thought working memory (F-14, TH-6, a bounded slice):
src/thought/kv (types.rs, fork.rs, write.rs, free.rs), over one pool and
the thoughts that use it. `refs p` is the share count of page `p`; `free`
is the free list, written here head first: the Rust pops and pushes at the
end of a Vec, this model at the head of a list, and `Pool::new` gives
(0..n).rev(), whose end is page 0, so `init` is [0, 1, ..., n - 1]. A thought
is its list of physical pages; `ts` lists the thoughts. `fork`, `write`,
`append` and `release` act on thought `j`; a missing `j` is `noThought`,
not a Rust outcome (the caller holds the Kv). Each refusal returns before
any change, as the Rust does.
-/

namespace Formal.Thought.Kv

def MAX : Nat := 65535

def upd (f : Nat → Nat) (p v : Nat) : Nat → Nat := fun q => if q = p then v else f q

structure St where
  n : Nat
  refs : Nat → Nat
  free : List Nat
  ts : List (List Nat)

inductive Err
  | full
  | shared
  | past
  | noThought
  deriving DecidableEq

inductive W
  | inPlace (p : Nat)
  | copy (src dst : Nat)
  deriving DecidableEq

def init (n : Nat) : St := ⟨n, fun _ => 0, List.range n, []⟩

/-- `shares`: 0 outside the pool. -/
def shares (s : St) (p : Nat) : Nat := if p < s.n then s.refs p else 0

/-- The second loop of fork.rs: one more share of each page, in order. -/
def bump (r : Nat → Nat) : List Nat → (Nat → Nat)
  | [] => r
  | p :: t => bump (upd r p (r p + 1)) t

def fork (s : St) (j : Nat) : Except Err St :=
  match s.ts[j]? with
  | none => .error .noThought
  | some t =>
    if t.any (fun p => decide (MAX ≤ shares s p)) then .error .shared
    else .ok { s with refs := bump s.refs t, ts := s.ts ++ [t] }

def write (s : St) (j i : Nat) : Except Err (St × W) :=
  match s.ts[j]? with
  | none => .error .noThought
  | some t =>
    match t[i]? with
    | none => .error .past
    | some p =>
      if shares s p ≤ 1 then .ok (s, .inPlace p)
      else
        match s.free with
        | [] => .error .full
        | q :: rest =>
          let r := upd s.refs q 1
          .ok ({ s with refs := upd r p (r p - 1), free := rest, ts := s.ts.set j (t.set i q) }, .copy p q)

def append (s : St) (j : Nat) : Except Err (St × Nat) :=
  match s.ts[j]? with
  | none => .error .noThought
  | some t =>
    match s.free with
    | [] => .error .full
    | q :: rest => .ok ({ s with refs := upd s.refs q 1, free := rest, ts := s.ts.set j (t ++ [q]) }, q)

/-- The loop of free.rs. -/
def drop (n : Nat) : (Nat → Nat) × List Nat → List Nat → (Nat → Nat) × List Nat
  | rf, [] => rf
  | (r, f), p :: t =>
    if p < n ∧ 0 < r p then
      drop n (upd r p (r p - 1), if r p - 1 = 0 then p :: f else f) t
    else drop n (r, f) t

def release (s : St) (j : Nat) : Except Err St :=
  match s.ts[j]? with
  | none => .error .noThought
  | some t =>
    let rf := drop s.n (s.refs, s.free) t
    .ok { s with refs := rf.1, free := rf.2, ts := s.ts.eraseIdx j }

/-- How many times the thoughts name `p`. -/
def cnt (p : Nat) (ts : List (List Nat)) : Nat := (ts.map (List.count p)).sum

structure Inv (s : St) : Prop where
  refs_cnt : ∀ p, s.refs p = cnt p s.ts
  free_iff : ∀ p, p ∈ s.free ↔ p < s.n ∧ s.refs p = 0
  free_nodup : s.free.Nodup
  t_nodup : ∀ t ∈ s.ts, t.Nodup
  t_lt : ∀ t ∈ s.ts, ∀ p ∈ t, p < s.n
  bound : ∀ p, s.refs p ≤ MAX

end Formal.Thought.Kv
