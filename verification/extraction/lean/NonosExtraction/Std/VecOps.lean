/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The `Vec` operations kernel code calls and Aeneas does not model, defined
by the behaviour the Rust standard library documents. The shared library
(External.lean) imports this file, and module extraction takes these
definitions from it in place of an axiom per module.
-/
import Aeneas
open Aeneas Aeneas.Std Result

/-- `Vec::is_empty`: the length is zero. -/
@[rust_fun "alloc::vec::{alloc::vec::Vec<@T>}::is_empty"]
def alloc.vec.Vec.is_empty {T : Type} (_A : Type) (v : alloc.vec.Vec T) : Result Bool :=
  Aeneas.Std.Result.ok (v.val.length == 0)

@[step] theorem alloc.vec.Vec.is_empty_spec {T : Type} (A : Type) (v : alloc.vec.Vec T) :
    alloc.vec.Vec.is_empty A v ⦃ b => b = (v.val.length == 0) ⦄ := by
  simp [alloc.vec.Vec.is_empty]

/-- `Vec::pop`: the last element and the vector without it, or none and the
    vector unchanged when it is empty. -/
def alloc.vec.Vec.pop {T : Type} (A : Type) (v : alloc.vec.Vec T) :
    Result ((Option T) × (alloc.vec.Vec T)) :=
  match v.val.getLast? with
  | none => ok (none, v)
  | some x => ok (some x, ⟨v.val.dropLast, by
      have := v.property; rw [List.length_dropLast]; omega⟩)

/-- `Vec::remove`: the element at `i` and the vector without it; Rust panics
    when `i` is not below the length. -/
@[rust_fun "alloc::vec::{alloc::vec::Vec<@T>}::remove"]
def alloc.vec.Vec.remove {T : Type} (_A : Type) (v : alloc.vec.Vec T) (i : Std.Usize) :
    Result (T × (alloc.vec.Vec T)) :=
  if h : i.val < v.val.length then
    Aeneas.Std.Result.ok (v.val[i.val]'h,
      ⟨v.val.eraseIdx i.val, by have := v.property; simp [List.length_eraseIdx, h]; omega⟩)
  else .fail .panic

/-- `Vec::swap_remove`: the element at `i`, with the last element moved into its
    place; Rust panics when `i` is not below the length. -/
def alloc.vec.Vec.swap_remove {T : Type} (_A : Type) (v : alloc.vec.Vec T) (i : Std.Usize) :
    Result (T × (alloc.vec.Vec T)) :=
  if h : i.val < v.val.length then
    let last := v.val[v.val.length - 1]'(by omega)
    Aeneas.Std.Result.ok (v.val[i.val]'h,
      ⟨((v.val.set i.val last).dropLast), by
        have := v.property; simp only [List.length_dropLast, List.length_set]; omega⟩)
  else .fail .panic

/-- The elements a `retain` predicate keeps, front to back, with the closure
    state threaded through each call. -/
def retainList {T F : Type} (inst : core.ops.function.FnMut F T Bool) :
    List T → F → Result (List T)
  | [], _ => Aeneas.Std.Result.ok []
  | x :: xs, f => do
    let p ← inst.call_mut f x
    let rest ← retainList inst xs p.2
    Aeneas.Std.Result.ok (if p.1 then x :: rest else rest)

theorem retainList_length {T F : Type} (inst : core.ops.function.FnMut F T Bool) :
    ∀ (l : List T) (f : F) (r : List T), retainList inst l f = .ok r → r.length ≤ l.length
  | [], _, r, h => by simp only [retainList] at h; cases h; simp
  | x :: xs, f, r, h => by
    simp only [retainList] at h
    cases hc : inst.call_mut f x with
    | ok p =>
      rw [hc] at h
      simp only [bind_tc_ok] at h
      cases hr : retainList inst xs p.2 with
      | ok rest =>
        rw [hr] at h; simp only [bind_tc_ok, Result.ok.injEq] at h
        have := retainList_length inst xs p.2 rest hr
        subst h; split <;> simp <;> omega
      | fail e => rw [hr] at h; cases h
      | div => rw [hr] at h; cases h
    | fail e => rw [hc] at h; cases h
    | div => rw [hc] at h; cases h

/-- `Vec::retain`: the elements the predicate keeps, in order. -/
def alloc.vec.Vec.retain {T : Type} (_A : Type) {F : Type}
    (inst : core.ops.function.FnMut F T Bool) (v : alloc.vec.Vec T) (f : F) :
    Result (alloc.vec.Vec T) :=
  match h : retainList inst v.val f with
  | .ok r => Aeneas.Std.Result.ok ⟨r, le_trans (retainList_length inst _ _ _ h) v.property⟩
  | .fail e => .fail e
  | .div => .div

@[step] theorem alloc.vec.Vec.remove_spec {T : Type} (A : Type) (v : alloc.vec.Vec T)
    (i : Std.Usize) (h : i.val < v.val.length) :
    alloc.vec.Vec.remove A v i ⦃ _ => True ⦄ := by
  simp [alloc.vec.Vec.remove, h]
