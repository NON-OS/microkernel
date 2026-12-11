/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The two hand-provided external definitions for the extraction of Tide
direct-read rules, filled in from FunsExternal_Template.lean as Aeneas
prescribes. Each is the documented behavior of the Rust library function and
enters the trusted base: `ok_or` maps Some to Ok and None to the provided
error, as in Policy; `u64::div_ceil` is the quotient rounded up, refusing a
zero divisor as Rust panics on one.
-/

import Aeneas
import ImportRead.Types
open Aeneas Aeneas.Std Result
open nonos_import_read

/-- [core::num::{u64}::div_ceil]:
    Source: '/rustc/library/core/src/num/uint_macros.rs', lines 3755:8-3755:54
    Name pattern: [core::num::{u64}::div_ceil] -/
@[rust_fun "core::num::{u64}::div_ceil"]
def core.num.U64.div_ceil (a b : Std.U64) : Result Std.U64 := do
  let q ← a / b
  let r ← a % b
  if r = 0#u64 then ok q else q + 1#u64

/-- [core::option::{core::option::Option<T>}::ok_or]:
    Source: '/rustc/library/core/src/option.rs', lines 1334:4-1334:73
    Name pattern: [core::option::{core::option::Option<@T>}::ok_or] -/
@[rust_fun "core::option::{core::option::Option<@T>}::ok_or"]
def core.option.Option.ok_or
    {T : Type} {E : Type} (o : Option T) (e : E) :
    Result (core.result.Result T E) :=
  match o with
  | some x => ok (core.result.Result.Ok x)
  | none => ok (core.result.Result.Err e)
