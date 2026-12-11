/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Equality of tuples, the `PartialEq` the Rust standard library derives for
them: field by field, front to back, stopping at the first field that
differs. Kernel code compares 3- and 4-tuples and Aeneas does not model
these impls; the shared library (External.lean) imports this file, and
module extraction takes these definitions in place of an axiom per module.
-/
import Aeneas
open Aeneas Aeneas.Std Result

/-- `PartialEq` for a 3-tuple: field by field, stopping at the first that
    differs. -/
def TupleVUT.Insts.CoreCmpPartialEqTupleVUT.eq {V U T : Type} (i0 : core.cmp.PartialEq V V)
    (i1 : core.cmp.PartialEq U U) (i2 : core.cmp.PartialEq T T) (a b : V × U × T) :
    Result Bool := do
  let e0 ← i0.eq a.1 b.1
  if e0 then do
    let e1 ← i1.eq a.2.1 b.2.1
    if e1 then i2.eq a.2.2 b.2.2 else ok false
  else ok false

/-- `PartialEq::ne` for a 3-tuple: the negation of `eq`. -/
def TupleVUT.Insts.CoreCmpPartialEqTupleVUT.ne {V U T : Type} (i0 : core.cmp.PartialEq V V)
    (i1 : core.cmp.PartialEq U U) (i2 : core.cmp.PartialEq T T) (a b : V × U × T) :
    Result Bool := do
  let e ← TupleVUT.Insts.CoreCmpPartialEqTupleVUT.eq i0 i1 i2 a b
  ok (!e)

/-- `PartialEq` for a 4-tuple: field by field, stopping at the first that
    differs. -/
def TupleWVUT.Insts.CoreCmpPartialEqTupleWVUT.eq {W V U T : Type} (i0 : core.cmp.PartialEq W W)
    (i1 : core.cmp.PartialEq V V) (i2 : core.cmp.PartialEq U U) (i3 : core.cmp.PartialEq T T)
    (a b : W × V × U × T) : Result Bool := do
  let e0 ← i0.eq a.1 b.1
  if e0 then do
    let e1 ← i1.eq a.2.1 b.2.1
    if e1 then do
      let e2 ← i2.eq a.2.2.1 b.2.2.1
      if e2 then i3.eq a.2.2.2 b.2.2.2 else ok false
    else ok false
  else ok false
