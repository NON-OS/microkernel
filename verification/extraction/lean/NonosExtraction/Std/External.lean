/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Real definitions of the Rust standard-library functions kernel code calls and
Aeneas does not model. Without these, Aeneas declares each one an axiom in
every module that calls it, and no theorem about the caller can have a
standard axiom closure. Each definition follows the function documented
behaviour in core, and each carries the specification `step` uses.
-/
import Aeneas
import NonosExtraction.Std.Volatile
open Aeneas Aeneas.Std Result

namespace NonosExtraction.Std

/-- Saturating multiplication: the product, or the maximum of the type. -/
def satMul {ty : UScalarTy} (x y : UScalar ty) : UScalar ty :=
  ⟨BitVec.ofNat _ (Min.min (UScalar.max ty) (x.val * y.val))⟩

/-- `div_ceil`: the quotient rounded up. Rust panics on a zero divisor. -/
def divCeil {ty : UScalarTy} (x y : UScalar ty) : Result (UScalar ty) :=
  if y.val = 0 then fail .panic
  else ok ⟨BitVec.ofNat _ ((x.val + y.val - 1) / y.val)⟩

/-- `is_power_of_two`: exactly one bit set. -/
def isPow2 {ty : UScalarTy} (x : UScalar ty) : Bool :=
  x.val != 0 && (x.val &&& (x.val - 1)) == 0

/-- The smallest power of two at or above `n` (one for zero). -/
def nextPow2Nat (n : Nat) : Nat :=
  if n ≤ 1 then 1 else 2 ^ (Nat.log2 (n - 1) + 1)

/-- `next_power_of_two`. The kernel builds with overflow checks, and core marks
    this function `#[rustc_inherit_overflow_checks]`, so a result past the
    the maximum of the type is a panic, not the wrap-to-zero of an unchecked build. -/
def nextPow2 {ty : UScalarTy} (x : UScalar ty) : Result (UScalar ty) :=
  if nextPow2Nat x.val ≤ UScalar.max ty then ok ⟨BitVec.ofNat _ (nextPow2Nat x.val)⟩
  else fail .panic

theorem satMul_spec {ty : UScalarTy} (x y : UScalar ty) :
    (ok (satMul x y) : Result (UScalar ty)) ⦃ _ => True ⦄ := by simp

theorem divCeil_spec {ty : UScalarTy} (x y : UScalar ty) (h : y.val ≠ 0) :
    divCeil x y ⦃ _ => True ⦄ := by simp [divCeil, h]

theorem nextPow2_spec {ty : UScalarTy} (x : UScalar ty) (h : nextPow2Nat x.val ≤ UScalar.max ty) :
    nextPow2 x ⦃ _ => True ⦄ := by simp [nextPow2, h]

end NonosExtraction.Std

open NonosExtraction.Std

@[rust_fun "core::num::{u8}::saturating_mul"]
def core.num.U8.saturating_mul (x y : Std.U8) : Result Std.U8 := ok (satMul x y)
@[rust_fun "core::num::{u16}::saturating_mul"]
def core.num.U16.saturating_mul (x y : Std.U16) : Result Std.U16 := ok (satMul x y)
@[rust_fun "core::num::{u32}::saturating_mul"]
def core.num.U32.saturating_mul (x y : Std.U32) : Result Std.U32 := ok (satMul x y)
@[rust_fun "core::num::{u64}::saturating_mul"]
def core.num.U64.saturating_mul (x y : Std.U64) : Result Std.U64 := ok (satMul x y)
@[rust_fun "core::num::{usize}::saturating_mul"]
def core.num.Usize.saturating_mul (x y : Std.Usize) : Result Std.Usize := ok (satMul x y)

@[rust_fun "core::num::{u8}::div_ceil"]
def core.num.U8.div_ceil (x y : Std.U8) : Result Std.U8 := divCeil x y
@[rust_fun "core::num::{u16}::div_ceil"]
def core.num.U16.div_ceil (x y : Std.U16) : Result Std.U16 := divCeil x y
@[rust_fun "core::num::{u32}::div_ceil"]
def core.num.U32.div_ceil (x y : Std.U32) : Result Std.U32 := divCeil x y
@[rust_fun "core::num::{u64}::div_ceil"]
def core.num.U64.div_ceil (x y : Std.U64) : Result Std.U64 := divCeil x y
@[rust_fun "core::num::{usize}::div_ceil"]
def core.num.Usize.div_ceil (x y : Std.Usize) : Result Std.Usize := divCeil x y

@[rust_fun "core::num::{u8}::is_power_of_two"]
def core.num.U8.is_power_of_two (x : Std.U8) : Result Bool := ok (isPow2 x)
@[rust_fun "core::num::{u16}::is_power_of_two"]
def core.num.U16.is_power_of_two (x : Std.U16) : Result Bool := ok (isPow2 x)
@[rust_fun "core::num::{u32}::is_power_of_two"]
def core.num.U32.is_power_of_two (x : Std.U32) : Result Bool := ok (isPow2 x)
@[rust_fun "core::num::{u64}::is_power_of_two"]
def core.num.U64.is_power_of_two (x : Std.U64) : Result Bool := ok (isPow2 x)
@[rust_fun "core::num::{usize}::is_power_of_two"]
def core.num.Usize.is_power_of_two (x : Std.Usize) : Result Bool := ok (isPow2 x)

@[rust_fun "core::num::{u8}::next_power_of_two"]
def core.num.U8.next_power_of_two (x : Std.U8) : Result Std.U8 := nextPow2 x
@[rust_fun "core::num::{u16}::next_power_of_two"]
def core.num.U16.next_power_of_two (x : Std.U16) : Result Std.U16 := nextPow2 x
@[rust_fun "core::num::{u32}::next_power_of_two"]
def core.num.U32.next_power_of_two (x : Std.U32) : Result Std.U32 := nextPow2 x
@[rust_fun "core::num::{u64}::next_power_of_two"]
def core.num.U64.next_power_of_two (x : Std.U64) : Result Std.U64 := nextPow2 x
@[rust_fun "core::num::{usize}::next_power_of_two"]
def core.num.Usize.next_power_of_two (x : Std.Usize) : Result Std.Usize := nextPow2 x

/-! The ASCII byte classes, as `core::num::{u8}` defines them: digits are
`0`-`9`, upper case `A`-`Z`, lower case `a`-`z`, and graphic `!` to `~`. -/

@[rust_fun "core::num::{u8}::is_ascii_digit"]
def core.num.U8.is_ascii_digit (x : Std.U8) : Result Bool :=
  ok (decide (48 ≤ x.val ∧ x.val ≤ 57))
@[rust_fun "core::num::{u8}::is_ascii_uppercase"]
def core.num.U8.is_ascii_uppercase (x : Std.U8) : Result Bool :=
  ok (decide (65 ≤ x.val ∧ x.val ≤ 90))
@[rust_fun "core::num::{u8}::is_ascii_alphanumeric"]
def core.num.U8.is_ascii_alphanumeric (x : Std.U8) : Result Bool :=
  ok (decide ((48 ≤ x.val ∧ x.val ≤ 57) ∨ (65 ≤ x.val ∧ x.val ≤ 90) ∨
    (97 ≤ x.val ∧ x.val ≤ 122)))
@[rust_fun "core::num::{u8}::is_ascii_graphic"]
def core.num.U8.is_ascii_graphic (x : Std.U8) : Result Bool :=
  ok (decide (33 ≤ x.val ∧ x.val ≤ 126))

@[rust_fun "core::option::{core::option::Option<@T>}::map"]
def core.option.Option.map {T : Type} {U : Type} {F : Type}
    (inst : core.ops.function.FnOnce F T U) (o : Option T) (f : F) : Result (Option U) :=
  match o with
  | none => ok none
  | some t => do let u ← inst.call_once f t; ok (some u)

@[rust_fun "core::option::{core::ops::try_trait::Try<core::option::Option<@T>>}::branch"]
def core.option.Option.Insts.CoreOpsTry_traitTry.branch {T : Type} (o : Option T) :
    Result (core.ops.control_flow.ControlFlow (Option core.convert.Infallible) T) :=
  match o with
  | none => ok (.Break none)
  | some t => ok (.Continue t)

@[rust_fun
  "core::option::{core::ops::try_trait::FromResidual<core::option::Option<@T>, core::option::Option<core::convert::Infallible>>}::from_residual"]
def core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual
    (T : Type) (_ : Option core.convert.Infallible) : Result (Option T) := ok none

/-! Specifications `step` uses at call sites. -/

@[step] theorem core.num.U8.saturating_mul_spec (x y : Std.U8) :
    core.num.U8.saturating_mul x y ⦃ _ => True ⦄ := by simp [core.num.U8.saturating_mul]
@[step] theorem core.num.U16.saturating_mul_spec (x y : Std.U16) :
    core.num.U16.saturating_mul x y ⦃ _ => True ⦄ := by simp [core.num.U16.saturating_mul]
@[step] theorem core.num.U32.saturating_mul_spec (x y : Std.U32) :
    core.num.U32.saturating_mul x y ⦃ _ => True ⦄ := by simp [core.num.U32.saturating_mul]
@[step] theorem core.num.U64.saturating_mul_spec (x y : Std.U64) :
    core.num.U64.saturating_mul x y ⦃ _ => True ⦄ := by simp [core.num.U64.saturating_mul]
@[step] theorem core.num.Usize.saturating_mul_spec (x y : Std.Usize) :
    core.num.Usize.saturating_mul x y ⦃ _ => True ⦄ := by simp [core.num.Usize.saturating_mul]

@[step] theorem core.num.U8.div_ceil_spec (x y : Std.U8) (h : y.val ≠ 0) :
    core.num.U8.div_ceil x y ⦃ _ => True ⦄ := divCeil_spec x y h
@[step] theorem core.num.U16.div_ceil_spec (x y : Std.U16) (h : y.val ≠ 0) :
    core.num.U16.div_ceil x y ⦃ _ => True ⦄ := divCeil_spec x y h
@[step] theorem core.num.U32.div_ceil_spec (x y : Std.U32) (h : y.val ≠ 0) :
    core.num.U32.div_ceil x y ⦃ _ => True ⦄ := divCeil_spec x y h
@[step] theorem core.num.U64.div_ceil_spec (x y : Std.U64) (h : y.val ≠ 0) :
    core.num.U64.div_ceil x y ⦃ _ => True ⦄ := divCeil_spec x y h
@[step] theorem core.num.Usize.div_ceil_spec (x y : Std.Usize) (h : y.val ≠ 0) :
    core.num.Usize.div_ceil x y ⦃ _ => True ⦄ := divCeil_spec x y h

@[step] theorem core.num.U8.is_power_of_two_spec (x : Std.U8) :
    core.num.U8.is_power_of_two x ⦃ _ => True ⦄ := by simp [core.num.U8.is_power_of_two]
@[step] theorem core.num.U16.is_power_of_two_spec (x : Std.U16) :
    core.num.U16.is_power_of_two x ⦃ _ => True ⦄ := by simp [core.num.U16.is_power_of_two]
@[step] theorem core.num.U32.is_power_of_two_spec (x : Std.U32) :
    core.num.U32.is_power_of_two x ⦃ _ => True ⦄ := by simp [core.num.U32.is_power_of_two]
@[step] theorem core.num.U64.is_power_of_two_spec (x : Std.U64) :
    core.num.U64.is_power_of_two x ⦃ _ => True ⦄ := by simp [core.num.U64.is_power_of_two]
@[step] theorem core.num.Usize.is_power_of_two_spec (x : Std.Usize) :
    core.num.Usize.is_power_of_two x ⦃ _ => True ⦄ := by simp [core.num.Usize.is_power_of_two]

@[step] theorem core.num.U8.is_ascii_digit_spec (x : Std.U8) :
    core.num.U8.is_ascii_digit x ⦃ _ => True ⦄ := by simp [core.num.U8.is_ascii_digit]
@[step] theorem core.num.U8.is_ascii_uppercase_spec (x : Std.U8) :
    core.num.U8.is_ascii_uppercase x ⦃ _ => True ⦄ := by simp [core.num.U8.is_ascii_uppercase]
@[step] theorem core.num.U8.is_ascii_alphanumeric_spec (x : Std.U8) :
    core.num.U8.is_ascii_alphanumeric x ⦃ _ => True ⦄ := by
  simp [core.num.U8.is_ascii_alphanumeric]
@[step] theorem core.num.U8.is_ascii_graphic_spec (x : Std.U8) :
    core.num.U8.is_ascii_graphic x ⦃ _ => True ⦄ := by simp [core.num.U8.is_ascii_graphic]

@[step] theorem core.option.Option.Insts.CoreOpsTry_traitTry.branch_spec {T : Type}
    (o : Option T) : core.option.Option.Insts.CoreOpsTry_traitTry.branch o ⦃ _ => True ⦄ := by
  match o with
  | none => simp [core.option.Option.Insts.CoreOpsTry_traitTry.branch]
  | some _ => simp [core.option.Option.Insts.CoreOpsTry_traitTry.branch]

@[step] theorem
    core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual_spec
    (T : Type) (o : Option core.convert.Infallible) :
    core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual T o
      ⦃ _ => True ⦄ := by
  simp [core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual]

/-- `Vec::pop`: the last element and the vector without it, or none and the
    vector unchanged when it is empty. -/
def alloc.vec.Vec.pop {T : Type} (A : Type) (v : alloc.vec.Vec T) :
    Result ((Option T) × (alloc.vec.Vec T)) :=
  match v.val.getLast? with
  | none => ok (none, v)
  | some x => ok (some x, ⟨v.val.dropLast, by
      have := v.property; rw [List.length_dropLast]; omega⟩)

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

/-- `Result::is_err`. -/
def core.result.Result.is_err {T E : Type} (r : core.result.Result T E) : Result Bool :=
  match r with
  | .Ok _ => ok false
  | .Err _ => ok true

/-- `Option<Option<T>>::flatten`. -/
def core.option.OptionOption.flatten {T : Type} (o : Option (Option T)) : Result (Option T) :=
  match o with
  | some inner => ok inner
  | none => ok none

/-- `usize::abs_diff`: the distance between the two, which always fits. -/
def core.num.Usize.abs_diff (x y : Std.Usize) : Result Std.Usize :=
  ok ⟨BitVec.ofNat _ (if x.val < y.val then y.val - x.val else x.val - y.val)⟩

/-- `PartialEq::ne` for a 3-tuple: the negation of `eq`. -/
def TupleVUT.Insts.CoreCmpPartialEqTupleVUT.ne {V U T : Type} (i0 : core.cmp.PartialEq V V)
    (i1 : core.cmp.PartialEq U U) (i2 : core.cmp.PartialEq T T) (a b : V × U × T) :
    Result Bool := do
  let e ← TupleVUT.Insts.CoreCmpPartialEqTupleVUT.eq i0 i1 i2 a b
  ok (!e)

/-- `<u64 as BitAnd<&u64>>::bitand`: the bitwise and, the right operand by
    reference. -/
def U64.Insts.CoreOpsBitBitAndShared0U64U64.bitand (x y : Std.U64) : Result Std.U64 :=
  ok (x &&& y)

/-- `Range::contains`: `start <= item` and `item < end`. -/
@[rust_fun "core::ops::range::{core::ops::range::Range<@Idx>}::contains"]
def core.ops.range.Range.contains {Idx : Type} {U : Type}
    (_ : core.cmp.PartialOrd Idx Idx) (inst1 : core.cmp.PartialOrd Idx U)
    (inst2 : core.cmp.PartialOrd U Idx) (r : core.ops.range.Range Idx) (item : U) :
    Result Bool := do
  let lo ← inst1.le r.start item
  if lo then inst2.lt item r.«end» else ok false

/-- `RangeInclusive::contains`: `start <= item` and `item <= end`, where an
    the end of exhausted range bound is exclusive (`RangeBounds::end_bound` returns
    `Excluded(end)` once the iterator has yielded its last element). -/
@[rust_fun "core::ops::range::{core::ops::range::RangeInclusive<@Idx>}::contains"]
def core.ops.range.RangeInclusive.contains {Idx : Type} {U : Type}
    (_ : core.cmp.PartialOrd Idx Idx) (inst1 : core.cmp.PartialOrd Idx U)
    (inst2 : core.cmp.PartialOrd U Idx) (r : core.ops.range.RangeInclusive Idx) (item : U) :
    Result Bool := do
  let lo ← inst1.le r.start item
  if lo then
    if r.exhausted then inst2.lt item r.«end» else inst2.le item r.«end»
  else ok false

/-! ### Option and Result combinators (batch 2) -/

@[rust_fun "core::option::{core::option::Option<@T>}::ok_or"]
def core.option.Option.ok_or {T : Type} {E : Type} (o : Option T) (e : E) :
    Result (core.result.Result T E) :=
  match o with
  | some t => Aeneas.Std.Result.ok (.Ok t)
  | none => Aeneas.Std.Result.ok (.Err e)

@[rust_fun "core::result::{core::result::Result<@T, @E>}::ok"]
def core.result.Result.ok {T : Type} {E : Type} (r : core.result.Result T E) : Result (Option T) :=
  match r with
  | .Ok t => Aeneas.Std.Result.ok (some t)
  | .Err _ => Aeneas.Std.Result.ok none

@[rust_fun "core::bool::{bool}::then_some"]
def core.bool.Bool.then_some {T : Type} (b : Bool) (t : T) : Result (Option T) :=
  Aeneas.Std.Result.ok (if b then some t else none)

@[rust_fun "core::option::{core::option::Option<&'0 @T>}::copied"]
def core.option.OptionShared0T.copied {T : Type} (_ : core.marker.Copy T) (o : Option T) :
    Result (Option T) := Aeneas.Std.Result.ok o

@[rust_fun "core::result::{core::result::Result<@T, @E>}::unwrap_or"]
def core.result.Result.unwrap_or {T : Type} {E : Type} (r : core.result.Result T E) (d : T) :
    Result T :=
  match r with
  | .Ok t => Aeneas.Std.Result.ok t
  | .Err _ => Aeneas.Std.Result.ok d

@[rust_fun "core::option::{core::option::Option<@T>}::is_some_and"]
def core.option.Option.is_some_and {T : Type} {T1 : Type}
    (inst : core.ops.function.FnOnce T1 T Bool) (o : Option T) (f : T1) : Result Bool :=
  match o with
  | none => Aeneas.Std.Result.ok false
  | some t => inst.call_once f t

@[rust_fun "core::result::{core::result::Result<@T, @E>}::map_err"]
def core.result.Result.map_err {T : Type} {E : Type} {F : Type} {O : Type}
    (inst : core.ops.function.FnOnce O E F) (r : core.result.Result T E) (op : O) :
    Result (core.result.Result T F) :=
  match r with
  | .Ok t => Aeneas.Std.Result.ok (.Ok t)
  | .Err e => do let f ← inst.call_once op e; Aeneas.Std.Result.ok (.Err f)

@[rust_fun
  "core::option::{core::cmp::PartialEq<core::option::Option<@T>, core::option::Option<@T>>}::eq"]
def core.option.Option.Insts.CoreCmpPartialEqOption.eq {T : Type}
    (inst : core.cmp.PartialEq T T) (a b : Option T) : Result Bool :=
  match a, b with
  | none, none => Aeneas.Std.Result.ok true
  | some x, some y => inst.eq x y
  | _, _ => Aeneas.Std.Result.ok false

/-- `Option` `ne` is the default of the trait, the negation of `eq`. -/
@[rust_fun
  "core::option::{core::cmp::PartialEq<core::option::Option<@T>, core::option::Option<@T>>}::ne"]
def core.option.Option.Insts.CoreCmpPartialEqOption.ne {T : Type}
    (inst : core.cmp.PartialEq T T) (a b : Option T) : Result Bool := do
  let r ← core.option.Option.Insts.CoreCmpPartialEqOption.eq inst a b
  Aeneas.Std.Result.ok (!r)

@[step] theorem core.option.Option.ok_or_spec {T E : Type} (o : Option T) (e : E) :
    core.option.Option.ok_or o e ⦃ _ => True ⦄ := by
  match o with
  | none => simp [core.option.Option.ok_or]
  | some _ => simp [core.option.Option.ok_or]
@[step] theorem core.result.Result.ok_spec {T E : Type} (r : core.result.Result T E) :
    core.result.Result.ok r ⦃ _ => True ⦄ := by
  match r with
  | .Ok _ => simp [core.result.Result.ok]
  | .Err _ => simp [core.result.Result.ok]
@[step] theorem core.bool.Bool.then_some_spec {T : Type} (b : Bool) (t : T) :
    core.bool.Bool.then_some b t ⦃ _ => True ⦄ := by simp [core.bool.Bool.then_some]
@[step] theorem core.option.OptionShared0T.copied_spec {T : Type} (i : core.marker.Copy T)
    (o : Option T) : core.option.OptionShared0T.copied i o ⦃ _ => True ⦄ := by
  simp [core.option.OptionShared0T.copied]
@[step] theorem core.result.Result.unwrap_or_spec {T E : Type} (r : core.result.Result T E) (d : T) :
    core.result.Result.unwrap_or r d ⦃ _ => True ⦄ := by
  match r with
  | .Ok _ => simp [core.result.Result.unwrap_or]
  | .Err _ => simp [core.result.Result.unwrap_or]

/-! Batch 3: option and boolean combinators, tuple and slice equality, slice
iterator folds, and integer conversions. A combinator that takes a closure
fails exactly when the closure does, so its specification asks that of the
closure; `step` then proves the closure at each call site. -/

namespace NonosExtraction.Std

/-- Element-wise slice equality with Rust short-circuit order. -/
def listEq {T U : Type} (inst : core.cmp.PartialEq T U) : List T → List U → Result Bool
  | [], [] => .ok true
  | a :: xs, b :: ys => do
    let e ← inst.eq a b
    if e then listEq inst xs ys else .ok false
  | _, _ => .ok false

/-- `Iterator::any` over the remaining elements, with the position it stops at. -/
def iterAny {T F : Type} (inst : core.ops.function.FnMut F T Bool) :
    List T → F → Nat → Result (Bool × Nat)
  | [], _, i => .ok (false, i)
  | x :: xs, f, i => do
    let r ← inst.call_mut f x
    if r.1 then .ok (true, i + 1) else iterAny inst xs r.2 (i + 1)

/-- `Iterator::all`: stops at the first element the predicate rejects. -/
def iterAll {T F : Type} (inst : core.ops.function.FnMut F T Bool) :
    List T → F → Nat → Result (Bool × Nat)
  | [], _, i => .ok (true, i)
  | x :: xs, f, i => do
    let r ← inst.call_mut f x
    if r.1 then iterAll inst xs r.2 (i + 1) else .ok (false, i + 1)

/-- `Iterator::position`: the index, from the place of the iterator, of the first
    element the predicate accepts, and how far the iterator went. -/
def iterPosition {T F : Type} (inst : core.ops.function.FnMut F T Bool) :
    List T → F → Nat → Nat → Result (Option Nat × Nat)
  | [], _, _, i => .ok (none, i)
  | x :: xs, f, n, i => do
    let r ← inst.call_mut f x
    if r.1 then .ok (some n, i + 1) else iterPosition inst xs r.2 (n + 1) (i + 1)

/-- `Iterator::fold`. -/
def iterFold {T B F : Type} (inst : core.ops.function.FnMut F (B × T) B) :
    List T → B → F → Result B
  | [], acc, _ => .ok acc
  | x :: xs, acc, f => do
    let r ← inst.call_mut f (acc, x)
    iterFold inst xs r.1 r.2

end NonosExtraction.Std

open NonosExtraction.Std

@[rust_fun "core::option::{core::option::Option<@T>}::filter"]
def core.option.Option.filter {T P : Type} (inst : core.ops.function.FnOnce P T Bool)
    (o : Option T) (p : P) : Result (Option T) :=
  match o with
  | none => Aeneas.Std.Result.ok none
  | some t => do
    let b ← inst.call_once p t
    Aeneas.Std.Result.ok (if b then some t else none)

@[rust_fun "core::option::{core::option::Option<@T>}::and_then"]
def core.option.Option.and_then {T U F : Type}
    (inst : core.ops.function.FnOnce F T (Option U)) (o : Option T) (f : F) :
    Result (Option U) :=
  match o with
  | none => Aeneas.Std.Result.ok none
  | some t => inst.call_once f t

@[rust_fun "core::option::{core::option::Option<@T>}::is_none_or"]
def core.option.Option.is_none_or {T T1 : Type} (inst : core.ops.function.FnOnce T1 T Bool)
    (o : Option T) (f : T1) : Result Bool :=
  match o with
  | none => Aeneas.Std.Result.ok true
  | some t => inst.call_once f t

@[rust_fun "core::option::{core::option::Option<@T>}::as_ref"]
def core.option.Option.as_ref {T : Type} (o : Option T) : Result (Option T) :=
  Aeneas.Std.Result.ok o

@[rust_fun "core::option::{core::default::Default for core::option::Option<@T>}::default"]
def core.option.Option.Insts.CoreDefaultDefault.default (T : Type) : Result (Option T) :=
  Aeneas.Std.Result.ok none

/-- `Option::unwrap_or_default`: the value, or the default of the type. -/
@[rust_fun "core::option::{core::option::Option<@T>}::unwrap_or_default"]
def core.option.Option.unwrap_or_default {T : Type} (inst : core.default.Default T) (o : Option T) :
    Result T :=
  match o with
  | some t => Aeneas.Std.Result.ok t
  | none => inst.default

@[rust_fun "alloc::vec::{core::default::Default for alloc::vec::Vec<@T>}::default"]
def alloc.vec.Vec.Insts.CoreDefaultDefault.default (T : Type) : Result (alloc.vec.Vec T) :=
  Aeneas.Std.Result.ok (alloc.vec.Vec.new T)

@[rust_fun "core::option::{core::clone::Clone for core::option::Option<@T>}::clone"]
def core.option.Option.Insts.CoreCloneClone.clone {T : Type} (inst : core.clone.Clone T)
    (o : Option T) : Result (Option T) :=
  match o with
  | none => Aeneas.Std.Result.ok none
  | some t => do let t ← inst.clone t; Aeneas.Std.Result.ok (some t)

@[rust_fun "core::bool::{bool}::then"]
def core.bool.Bool.then {T F : Type} (inst : core.ops.function.FnOnce F Unit T)
    (b : Bool) (f : F) : Result (Option T) :=
  if b then do let t ← inst.call_once f (); Aeneas.Std.Result.ok (some t)
  else Aeneas.Std.Result.ok none

@[rust_fun "core::tuple::{core::cmp::PartialEq<(@U, @T), (@U, @T)>}::eq"]
def Pair.Insts.CoreCmpPartialEqPair.eq {U T : Type} (i1 : core.cmp.PartialEq U U)
    (i2 : core.cmp.PartialEq T T) (a b : U × T) : Result Bool := do
  let e ← i1.eq a.1 b.1
  if e then i2.eq a.2 b.2 else Aeneas.Std.Result.ok false

/-- `<[T]>::first`: the first element, if any. -/
@[rust_fun "core::slice::{[@T]}::first"]
def core.slice.Slice.first {T : Type} (s : Slice T) : Result (Option T) :=
  Aeneas.Std.Result.ok s.val.head?

@[step] theorem core.slice.Slice.first_spec {T : Type} (s : Slice T) :
    core.slice.Slice.first s ⦃ o => o = s.val.head? ⦄ := by
  simp [core.slice.Slice.first]

@[rust_fun "core::array::equality::{core::cmp::PartialEq<[@T], [@U; @N]>}::eq"]
def Slice.Insts.CoreCmpPartialEqArray.eq {T U : Type} {N : Std.Usize}
    (inst : core.cmp.PartialEq T U) (s : Slice T) (a : Array U N) : Result Bool :=
  if s.val.length = a.val.length then listEq inst s.val a.val
  else Aeneas.Std.Result.ok false

@[rust_fun "core::array::equality::{core::cmp::PartialEq<[@T], [@U; @N]>}::ne"]
def Slice.Insts.CoreCmpPartialEqArray.ne {T U : Type} {N : Std.Usize}
    (inst : core.cmp.PartialEq T U) (s : Slice T) (a : Array U N) : Result Bool := do
  let e ← Slice.Insts.CoreCmpPartialEqArray.eq inst s a
  Aeneas.Std.Result.ok (!e)

@[rust_fun
  "core::slice::iter::{core::iter::traits::iterator::Iterator<core::slice::iter::Iter<'a, @T>, &'a @T>}::any"]
def core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.any {T F : Type}
    (inst : core.ops.function.FnMut F T Bool) (it : core.slice.iter.Iter T) (f : F) :
    Result (Bool × core.slice.iter.Iter T) := do
  let r ← iterAny inst (it.slice.val.drop it.i) f it.i
  Aeneas.Std.Result.ok (r.1, { it with i := r.2 })

@[rust_fun
  "core::slice::iter::{core::iter::traits::iterator::Iterator<core::slice::iter::Iter<'a, @T>, &'a @T>}::all"]
def core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.all {T F : Type}
    (inst : core.ops.function.FnMut F T Bool) (it : core.slice.iter.Iter T) (f : F) :
    Result (Bool × core.slice.iter.Iter T) := do
  let r ← iterAll inst (it.slice.val.drop it.i) f it.i
  Aeneas.Std.Result.ok (r.1, { it with i := r.2 })

/-- A found index is below the length of the slice, which a `Slice` keeps within
    `usize`, so the conversion below loses nothing. -/
@[rust_fun
  "core::slice::iter::{core::iter::traits::iterator::Iterator<core::slice::iter::Iter<'a, @T>, &'a @T>}::position"]
def core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.position {T F : Type}
    (inst : core.ops.function.FnMut F T Bool) (it : core.slice.iter.Iter T) (f : F) :
    Result (Option Std.Usize × core.slice.iter.Iter T) := do
  let r ← iterPosition inst (it.slice.val.drop it.i) f 0 it.i
  Aeneas.Std.Result.ok (r.1.map (fun n => ⟨BitVec.ofNat _ n⟩), { it with i := r.2 })

/-- `Iterator::all` on `Zip<A, B>`: take the next of `A`, then of `B`; stop
    with true when either is exhausted, with false at the first pair the
    predicate rejects. `Zip::next` asks `B` only once `A` has yielded. -/
@[rust_fun
  "core::iter::adapters::zip::{core::iter::traits::iterator::Iterator<core::iter::adapters::zip::Zip<@A, @B>, (@Clause0_Item, @Clause1_Item)>}::all"]
def core.iter.adapters.zip.Zip.Insts.CoreIterTraitsIteratorIteratorPair.all
    {A B F I1 I2 : Type} (iA : core.iter.traits.iterator.Iterator A I1)
    (iB : core.iter.traits.iterator.Iterator B I2)
    (inst : core.ops.function.FnMut F (I1 × I2) Bool)
    (z : core.iter.adapters.zip.Zip A B) (f : F) :
    Result (Bool × core.iter.adapters.zip.Zip A B) :=
  loop (fun (st : core.iter.adapters.zip.Zip A B × F) => do
    let (oa, a') ← iA.next st.1.fst
    match oa with
    | none => Aeneas.Std.Result.ok (.done (true, ⟨a', st.1.snd⟩))
    | some x => do
      let (ob, b') ← iB.next st.1.snd
      match ob with
      | none => Aeneas.Std.Result.ok (.done (true, ⟨a', b'⟩))
      | some y => do
        let (r, f') ← inst.call_mut st.2 (x, y)
        if r then Aeneas.Std.Result.ok (.cont (⟨a', b'⟩, f'))
        else Aeneas.Std.Result.ok (.done (false, ⟨a', b'⟩))) (z, f)

/-- `Iterator::count` on a slice iterator: the elements left. -/
@[rust_fun
  "core::slice::iter::{core::iter::traits::iterator::Iterator<core::slice::iter::Iter<'a, @T>, &'a @T>}::count"]
def core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.count {T : Type}
    (it : core.slice.iter.Iter T) : Result Std.Usize :=
  Aeneas.Std.Result.ok ⟨BitVec.ofNat _ (it.slice.val.length - it.i)⟩

@[rust_fun
  "core::slice::iter::{core::iter::traits::iterator::Iterator<core::slice::iter::Iter<'a, @T>, &'a @T>}::fold"]
def core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.fold {T B F : Type}
    (inst : core.ops.function.FnMut F (B × T) B) (it : core.slice.iter.Iter T) (init : B)
    (f : F) : Result B :=
  iterFold inst (it.slice.val.drop it.i) init f

@[rust_fun "core::num::{u32}::wrapping_neg"]
def core.num.U32.wrapping_neg (x : Std.U32) : Result Std.U32 :=
  Aeneas.Std.Result.ok (UScalar.wrapping_sub 0#u32 x)

/-- `checked_shl`: `None` once the shift reaches the width; bits shifted past
    the top are discarded, as in Rust. -/
@[rust_fun "core::num::{u64}::checked_shl"]
def core.num.U64.checked_shl (x : Std.U64) (s : Std.U32) : Result (Option Std.U64) :=
  if s.val < 64 then Aeneas.Std.Result.ok (some ⟨x.bv.shiftLeft s.val⟩)
  else Aeneas.Std.Result.ok none

@[rust_fun
  "core::convert::num::ptr_try_from_impls::{core::convert::TryFrom<u64, usize, core::num::error::TryFromIntError>}::try_from"]
def Usize.Insts.CoreConvertTryFromU64TryFromIntError.try_from (x : Std.U64) :
    Result (core.result.Result Std.Usize core.num.error.TryFromIntError) :=
  core.num.tryFromUScalar .Usize x

@[rust_fun
  "core::convert::num::{core::convert::TryFrom<u128, u64, core::num::error::TryFromIntError>}::try_from"]
def U64.Insts.CoreConvertTryFromU128TryFromIntError.try_from (x : Std.U128) :
    Result (core.result.Result Std.U64 core.num.error.TryFromIntError) :=
  core.num.tryFromUScalar .U64 x

@[rust_fun
  "core::convert::num::{core::convert::TryFrom<u64, u16, core::num::error::TryFromIntError>}::try_from"]
def U16.Insts.CoreConvertTryFromU64TryFromIntError.try_from (x : Std.U64) :
    Result (core.result.Result Std.U16 core.num.error.TryFromIntError) :=
  core.num.tryFromUScalar .U16 x

/-! Specifications. The conversions, defaults and arithmetic never fail; each
combinator never fails when its closure never fails. -/

@[step] theorem core.num.U32.wrapping_neg_spec (x : Std.U32) :
    core.num.U32.wrapping_neg x ⦃ _ => True ⦄ := by simp [core.num.U32.wrapping_neg]
@[step] theorem core.num.U64.checked_shl_spec (x : Std.U64) (s : Std.U32) :
    core.num.U64.checked_shl x s ⦃ _ => True ⦄ := by
  unfold core.num.U64.checked_shl; split <;> simp
@[step] theorem Usize.Insts.CoreConvertTryFromU64TryFromIntError.try_from_spec (x : Std.U64) :
    Usize.Insts.CoreConvertTryFromU64TryFromIntError.try_from x ⦃ _ => True ⦄ := by
  unfold Usize.Insts.CoreConvertTryFromU64TryFromIntError.try_from core.num.tryFromUScalar
  split <;> simp
@[step] theorem U64.Insts.CoreConvertTryFromU128TryFromIntError.try_from_spec (x : Std.U128) :
    U64.Insts.CoreConvertTryFromU128TryFromIntError.try_from x ⦃ _ => True ⦄ := by
  unfold U64.Insts.CoreConvertTryFromU128TryFromIntError.try_from core.num.tryFromUScalar
  split <;> simp
@[step] theorem U16.Insts.CoreConvertTryFromU64TryFromIntError.try_from_spec (x : Std.U64) :
    U16.Insts.CoreConvertTryFromU64TryFromIntError.try_from x ⦃ _ => True ⦄ := by
  unfold U16.Insts.CoreConvertTryFromU64TryFromIntError.try_from core.num.tryFromUScalar
  split <;> simp
@[step] theorem core.option.Option.as_ref_spec {T : Type} (o : Option T) :
    core.option.Option.as_ref o ⦃ _ => True ⦄ := by simp [core.option.Option.as_ref]
@[step] theorem core.option.Option.Insts.CoreDefaultDefault.default_spec (T : Type) :
    core.option.Option.Insts.CoreDefaultDefault.default T ⦃ _ => True ⦄ := by
  simp [core.option.Option.Insts.CoreDefaultDefault.default]
@[step] theorem core.option.Option.unwrap_or_default_spec {T : Type} (inst : core.default.Default T)
    (o : Option T) (h : inst.default ⦃ _ => True ⦄) :
    core.option.Option.unwrap_or_default inst o ⦃ _ => True ⦄ := by
  rcases o with _ | t
  · exact h
  · simp [core.option.Option.unwrap_or_default]
@[step] theorem alloc.vec.Vec.Insts.CoreDefaultDefault.default_spec (T : Type) :
    alloc.vec.Vec.Insts.CoreDefaultDefault.default T ⦃ _ => True ⦄ := by
  simp [alloc.vec.Vec.Insts.CoreDefaultDefault.default]

@[step] theorem core.option.Option.filter_spec {T P : Type}
    (inst : core.ops.function.FnOnce P T Bool) (o : Option T) (p : P)
    (h : ∀ t, inst.call_once p t ⦃ _ => True ⦄) :
    core.option.Option.filter inst o p ⦃ _ => True ⦄ := by
  unfold core.option.Option.filter
  match o with
  | none => simp
  | some t =>
    simp only
    have := h t
    cases hc : inst.call_once p t <;> simp_all
@[step] theorem core.option.Option.and_then_spec {T U F : Type}
    (inst : core.ops.function.FnOnce F T (Option U)) (o : Option T) (f : F)
    (h : ∀ t, inst.call_once f t ⦃ _ => True ⦄) :
    core.option.Option.and_then inst o f ⦃ _ => True ⦄ := by
  unfold core.option.Option.and_then
  match o with
  | none => simp
  | some t => exact h t
@[step] theorem core.option.Option.is_none_or_spec {T T1 : Type}
    (inst : core.ops.function.FnOnce T1 T Bool) (o : Option T) (f : T1)
    (h : ∀ t, inst.call_once f t ⦃ _ => True ⦄) :
    core.option.Option.is_none_or inst o f ⦃ _ => True ⦄ := by
  unfold core.option.Option.is_none_or
  match o with
  | none => simp
  | some t => exact h t
@[step] theorem core.option.Option.Insts.CoreCloneClone.clone_spec {T : Type}
    (inst : core.clone.Clone T) (o : Option T) (h : ∀ t, inst.clone t ⦃ _ => True ⦄) :
    core.option.Option.Insts.CoreCloneClone.clone inst o ⦃ _ => True ⦄ := by
  unfold core.option.Option.Insts.CoreCloneClone.clone
  match o with
  | none => simp
  | some t =>
    simp only
    have := h t
    cases hc : inst.clone t <;> simp_all
@[step] theorem core.bool.Bool.then_spec {T F : Type} (inst : core.ops.function.FnOnce F Unit T)
    (b : Bool) (f : F) (h : inst.call_once f () ⦃ _ => True ⦄) :
    core.bool.Bool.then inst b f ⦃ _ => True ⦄ := by
  unfold core.bool.Bool.then
  split
  · cases hc : inst.call_once f () <;> simp_all
  · simp
@[step] theorem Pair.Insts.CoreCmpPartialEqPair.eq_spec {U T : Type}
    (i1 : core.cmp.PartialEq U U) (i2 : core.cmp.PartialEq T T) (a b : U × T)
    (h1 : i1.eq a.1 b.1 ⦃ _ => True ⦄) (h2 : i2.eq a.2 b.2 ⦃ _ => True ⦄) :
    Pair.Insts.CoreCmpPartialEqPair.eq i1 i2 a b ⦃ _ => True ⦄ := by
  unfold Pair.Insts.CoreCmpPartialEqPair.eq
  cases hc : i1.eq a.1 b.1 <;> simp_all
  split <;> simp_all

theorem NonosExtraction.Std.listEq_spec {T U : Type} (inst : core.cmp.PartialEq T U)
    (h : ∀ a b, inst.eq a b ⦃ _ => True ⦄) :
    ∀ xs ys, listEq inst xs ys ⦃ _ => True ⦄
  | [], [] => by simp [listEq]
  | [], _ :: _ => by simp [listEq]
  | _ :: _, [] => by simp [listEq]
  | a :: xs, b :: ys => by
    have ha := h a b
    have ih := NonosExtraction.Std.listEq_spec inst h xs ys
    simp only [listEq]
    cases hc : inst.eq a b <;> simp_all
    split <;> simp_all

@[step] theorem Slice.Insts.CoreCmpPartialEqArray.eq_spec {T U : Type} {N : Std.Usize}
    (inst : core.cmp.PartialEq T U) (s : Slice T) (a : Array U N)
    (h : ∀ x y, inst.eq x y ⦃ _ => True ⦄) :
    Slice.Insts.CoreCmpPartialEqArray.eq inst s a ⦃ _ => True ⦄ := by
  unfold Slice.Insts.CoreCmpPartialEqArray.eq
  split
  · exact NonosExtraction.Std.listEq_spec inst h _ _
  · simp
@[step] theorem Slice.Insts.CoreCmpPartialEqArray.ne_spec {T U : Type} {N : Std.Usize}
    (inst : core.cmp.PartialEq T U) (s : Slice T) (a : Array U N)
    (h : ∀ x y, inst.eq x y ⦃ _ => True ⦄) :
    Slice.Insts.CoreCmpPartialEqArray.ne inst s a ⦃ _ => True ⦄ := by
  unfold Slice.Insts.CoreCmpPartialEqArray.ne
  have := Slice.Insts.CoreCmpPartialEqArray.eq_spec inst s a h
  cases hc : Slice.Insts.CoreCmpPartialEqArray.eq inst s a <;> simp_all

theorem NonosExtraction.Std.iterAny_spec {T F : Type} (inst : core.ops.function.FnMut F T Bool)
    (h : ∀ f x, inst.call_mut f x ⦃ _ => True ⦄) :
    ∀ xs f i, iterAny inst xs f i ⦃ _ => True ⦄
  | [], _, _ => by simp [iterAny]
  | x :: xs, f, i => by
    have hx := h f x
    simp only [iterAny]
    cases hc : inst.call_mut f x with
    | ok r =>
      obtain ⟨b, f'⟩ := r
      have ih := NonosExtraction.Std.iterAny_spec inst h xs f' (i + 1)
      simp only [bind_tc_ok]
      split <;> simp_all
    | fail _ => simp_all
    | div => simp_all
theorem NonosExtraction.Std.iterAll_spec {T F : Type} (inst : core.ops.function.FnMut F T Bool)
    (h : ∀ f x, inst.call_mut f x ⦃ _ => True ⦄) :
    ∀ xs f i, iterAll inst xs f i ⦃ _ => True ⦄
  | [], _, _ => by simp [iterAll]
  | x :: xs, f, i => by
    have hx := h f x
    simp only [iterAll]
    cases hc : inst.call_mut f x with
    | ok r =>
      obtain ⟨b, f'⟩ := r
      have ih := NonosExtraction.Std.iterAll_spec inst h xs f' (i + 1)
      simp only [bind_tc_ok]
      split <;> simp_all
    | fail _ => simp_all
    | div => simp_all
theorem NonosExtraction.Std.iterPosition_spec {T F : Type}
    (inst : core.ops.function.FnMut F T Bool) (h : ∀ f x, inst.call_mut f x ⦃ _ => True ⦄) :
    ∀ xs f n i, iterPosition inst xs f n i ⦃ _ => True ⦄
  | [], _, _, _ => by simp [iterPosition]
  | x :: xs, f, n, i => by
    have hx := h f x
    simp only [iterPosition]
    cases hc : inst.call_mut f x with
    | ok r =>
      obtain ⟨b, f'⟩ := r
      have ih := NonosExtraction.Std.iterPosition_spec inst h xs f' (n + 1) (i + 1)
      simp only [bind_tc_ok]
      split <;> simp_all
    | fail _ => simp_all
    | div => simp_all
theorem NonosExtraction.Std.iterFold_spec {T B F : Type}
    (inst : core.ops.function.FnMut F (B × T) B)
    (h : ∀ f a, inst.call_mut f a ⦃ _ => True ⦄) :
    ∀ xs acc f, iterFold inst xs acc f ⦃ _ => True ⦄
  | [], _, _ => by simp [iterFold]
  | x :: xs, acc, f => by
    have hx := h f (acc, x)
    simp only [iterFold]
    cases hc : inst.call_mut f (acc, x) with
    | ok r =>
      obtain ⟨acc', f'⟩ := r
      have ih := NonosExtraction.Std.iterFold_spec inst h xs acc' f'
      simp_all
    | fail _ => simp_all
    | div => simp_all

@[step] theorem core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.any_spec
    {T F : Type} (inst : core.ops.function.FnMut F T Bool) (it : core.slice.iter.Iter T) (f : F)
    (h : ∀ f x, inst.call_mut f x ⦃ _ => True ⦄) :
    core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.any inst it f
      ⦃ _ => True ⦄ := by
  unfold core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.any
  have := NonosExtraction.Std.iterAny_spec inst h (it.slice.val.drop it.i) f it.i
  cases hc : iterAny inst (it.slice.val.drop it.i) f it.i <;> simp_all
@[step] theorem core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.all_spec
    {T F : Type} (inst : core.ops.function.FnMut F T Bool) (it : core.slice.iter.Iter T) (f : F)
    (h : ∀ f x, inst.call_mut f x ⦃ _ => True ⦄) :
    core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.all inst it f
      ⦃ _ => True ⦄ := by
  unfold core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.all
  have := NonosExtraction.Std.iterAll_spec inst h (it.slice.val.drop it.i) f it.i
  cases hc : iterAll inst (it.slice.val.drop it.i) f it.i <;> simp_all
@[step] theorem core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.position_spec
    {T F : Type} (inst : core.ops.function.FnMut F T Bool) (it : core.slice.iter.Iter T) (f : F)
    (h : ∀ f x, inst.call_mut f x ⦃ _ => True ⦄) :
    core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.position inst it f
      ⦃ _ => True ⦄ := by
  unfold core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.position
  have := NonosExtraction.Std.iterPosition_spec inst h (it.slice.val.drop it.i) f 0 it.i
  cases hc : iterPosition inst (it.slice.val.drop it.i) f 0 it.i <;> simp_all
@[step] theorem core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.count_spec
    {T : Type} (it : core.slice.iter.Iter T) :
    core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.count it ⦃ _ => True ⦄ := by
  simp [core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.count]
@[step] theorem core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.fold_spec
    {T B F : Type} (inst : core.ops.function.FnMut F (B × T) B) (it : core.slice.iter.Iter T)
    (init : B) (f : F) (h : ∀ f a, inst.call_mut f a ⦃ _ => True ⦄) :
    core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.fold inst it init f
      ⦃ _ => True ⦄ :=
  NonosExtraction.Std.iterFold_spec inst h _ _ _

@[step] theorem core.option.Option.is_some_and_spec {T T1 : Type}
    (inst : core.ops.function.FnOnce T1 T Bool) (o : Option T) (f : T1)
    (h : ∀ t, inst.call_once f t ⦃ _ => True ⦄) :
    core.option.Option.is_some_and inst o f ⦃ _ => True ⦄ := by
  unfold core.option.Option.is_some_and
  match o with
  | none => simp
  | some t => exact h t
@[step] theorem core.result.Result.map_err_spec {T E F O : Type}
    (inst : core.ops.function.FnOnce O E F) (r : core.result.Result T E) (op : O)
    (h : ∀ e, inst.call_once op e ⦃ _ => True ⦄) :
    core.result.Result.map_err inst r op ⦃ _ => True ⦄ := by
  unfold core.result.Result.map_err
  match r with
  | .Ok _ => simp
  | .Err e =>
    simp only
    have := h e
    cases hc : inst.call_once op e <;> simp_all
@[step] theorem core.option.Option.Insts.CoreCmpPartialEqOption.eq_spec {T : Type}
    (inst : core.cmp.PartialEq T T) (a b : Option T) (h : ∀ x y, inst.eq x y ⦃ _ => True ⦄) :
    core.option.Option.Insts.CoreCmpPartialEqOption.eq inst a b ⦃ _ => True ⦄ := by
  unfold core.option.Option.Insts.CoreCmpPartialEqOption.eq
  match a, b with
  | none, none => simp
  | some x, some y => exact h x y
  | none, some _ => simp
  | some _, none => simp
@[step] theorem core.option.Option.Insts.CoreCmpPartialEqOption.ne_spec {T : Type}
    (inst : core.cmp.PartialEq T T) (a b : Option T) (h : ∀ x y, inst.eq x y ⦃ _ => True ⦄) :
    core.option.Option.Insts.CoreCmpPartialEqOption.ne inst a b ⦃ _ => True ⦄ := by
  unfold core.option.Option.Insts.CoreCmpPartialEqOption.ne
  have := core.option.Option.Insts.CoreCmpPartialEqOption.eq_spec inst a b h
  cases hc : core.option.Option.Insts.CoreCmpPartialEqOption.eq inst a b <;> simp_all
@[step] theorem core.option.Option.map_spec {T U F : Type}
    (inst : core.ops.function.FnOnce F T U) (o : Option T) (f : F)
    (h : ∀ t, inst.call_once f t ⦃ _ => True ⦄) :
    core.option.Option.map inst o f ⦃ _ => True ⦄ := by
  unfold core.option.Option.map
  match o with
  | none => simp
  | some t =>
    simp only
    have := h t
    cases hc : inst.call_once f t <;> simp_all

/-- `<[T]>::get` with a `usize` index: the element, and an element is returned
    only for an index inside the slice. Loops that walk an index while `get`
    answers need the second half to show the index stays in range. -/
@[step] theorem core.slice.Slice.get_usize_spec {T : Type} (s : Slice T) (i : Std.Usize) :
    core.slice.Slice.get (core.slice.index.SliceIndexUsizeSlice T) s i
      ⦃ o => o = s[i.val]? ∧ ∀ v, o = some v → i.val < s.length ⦄ := by
  simp only [core.slice.Slice.get, core.slice.index.SliceIndexUsizeSlice,
    core.slice.index.Usize.get, WP.spec_ok]
  refine ⟨by simp, fun v h => ?_⟩
  obtain ⟨hh, _⟩ := List.getElem?_eq_some_iff.mp (by simpa using h)
  simpa using hh

/-! Atomics. Aeneas leaves the atomic types and their operations as axioms in
every module that uses them. A cell is modelled by its value: Aeneas passes an
atomic by shared reference, so an update is not visible to the caller in this
model, and nothing here claims it is. What is modelled exactly is when an
operation panics, which is what a never-fails theorem is about: `load` panics
on `Release` and `AcqRel`, `store` on `Acquire` and `AcqRel`, a
`compare_exchange` on a failure ordering of `Release` or `AcqRel`, and `fence`
and `compiler_fence` on `Relaxed`. The arithmetic ones wrap and never panic. -/

@[rust_type "core::sync::atomic::Ordering"]
inductive core.sync.atomic.Ordering where
  | Relaxed : core.sync.atomic.Ordering
  | Release : core.sync.atomic.Ordering
  | Acquire : core.sync.atomic.Ordering
  | AcqRel : core.sync.atomic.Ordering
  | SeqCst : core.sync.atomic.Ordering
  deriving DecidableEq

@[rust_type "core::sync::atomic::Atomic", reducible] def core.sync.atomic.Atomic (T : Type) (_Storage : Type) : Type := T
@[rust_type "core::sync::atomic::private::Align1", reducible] def core.sync.atomic.private.Align1 (T : Type) : Type := T
@[rust_type "core::sync::atomic::private::Align2", reducible] def core.sync.atomic.private.Align2 (T : Type) : Type := T
@[rust_type "core::sync::atomic::private::Align4", reducible] def core.sync.atomic.private.Align4 (T : Type) : Type := T
@[rust_type "core::sync::atomic::private::Align8", reducible] def core.sync.atomic.private.Align8 (T : Type) : Type := T

namespace NonosExtraction.Std

/-- The orderings `load` accepts. -/
@[simp, step_simps] def loadOk : core.sync.atomic.Ordering → Bool
  | .Release | .AcqRel => false
  | _ => true
/-- The orderings `store` accepts. -/
@[simp, step_simps] def storeOk : core.sync.atomic.Ordering → Bool
  | .Acquire | .AcqRel => false
  | _ => true
/-- The orderings a fence accepts. -/
@[simp, step_simps] def fenceOk : core.sync.atomic.Ordering → Bool
  | .Relaxed => false
  | _ => true

def aLoad {T S : Type} (a : core.sync.atomic.Atomic T S) (o : core.sync.atomic.Ordering) : Result T :=
  if loadOk o then Aeneas.Std.Result.ok a else .fail .panic
def aStore {T S : Type} (_a : core.sync.atomic.Atomic T S) (_v : T) (o : core.sync.atomic.Ordering) : Result Unit :=
  if storeOk o then Aeneas.Std.Result.ok () else .fail .panic
/-- `swap`, `fetch_add`, `fetch_sub`: the old value; any ordering is valid. -/
def aRmw {T S : Type} (a : core.sync.atomic.Atomic T S) (_v : T) (_o : core.sync.atomic.Ordering) : Result T :=
  Aeneas.Std.Result.ok a
def aCas {T S : Type} [DecidableEq T] (a : core.sync.atomic.Atomic T S) (cur _new : T) (_s f : core.sync.atomic.Ordering) :
    Result (core.result.Result T T) :=
  if loadOk f then
    Aeneas.Std.Result.ok (if a = cur then .Ok a else .Err a)
  else .fail .panic

end NonosExtraction.Std
open NonosExtraction.Std

@[rust_fun "core::sync::atomic::fence"]
def core.sync.atomic.fence (o : core.sync.atomic.Ordering) : Result Unit :=
  if fenceOk o then Aeneas.Std.Result.ok () else .fail .panic
@[rust_fun "core::sync::atomic::compiler_fence"]
def core.sync.atomic.compiler_fence (o : core.sync.atomic.Ordering) : Result Unit :=
  if fenceOk o then Aeneas.Std.Result.ok () else .fail .panic

@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<bool, core::sync::atomic::private::Align1<u8>>}::new"]
def core.sync.atomic.AtomicBoolAlign1U8.new (v : Bool) : Result (core.sync.atomic.Atomic Bool (core.sync.atomic.private.Align1 Std.U8)) := Aeneas.Std.Result.ok v
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<bool, core::sync::atomic::private::Align1<u8>>}::load"]
def core.sync.atomic.AtomicBoolAlign1U8.load (a : core.sync.atomic.Atomic Bool (core.sync.atomic.private.Align1 Std.U8)) (o : core.sync.atomic.Ordering) : Result Bool := aLoad a o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<bool, core::sync::atomic::private::Align1<u8>>}::store"]
def core.sync.atomic.AtomicBoolAlign1U8.store (a : core.sync.atomic.Atomic Bool (core.sync.atomic.private.Align1 Std.U8)) (v : Bool) (o : core.sync.atomic.Ordering) : Result Unit := aStore a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<bool, core::sync::atomic::private::Align1<u8>>}::swap"]
def core.sync.atomic.AtomicBoolAlign1U8.swap (a : core.sync.atomic.Atomic Bool (core.sync.atomic.private.Align1 Std.U8)) (v : Bool) (o : core.sync.atomic.Ordering) : Result Bool := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u8, core::sync::atomic::private::Align1<u8>>}::new"]
def core.sync.atomic.AtomicU8Align1U8.new (v : Std.U8) : Result (core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) := Aeneas.Std.Result.ok v
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u8, core::sync::atomic::private::Align1<u8>>}::load"]
def core.sync.atomic.AtomicU8Align1U8.load (a : core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) (o : core.sync.atomic.Ordering) : Result Std.U8 := aLoad a o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u8, core::sync::atomic::private::Align1<u8>>}::store"]
def core.sync.atomic.AtomicU8Align1U8.store (a : core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) (v : Std.U8) (o : core.sync.atomic.Ordering) : Result Unit := aStore a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u8, core::sync::atomic::private::Align1<u8>>}::fetch_add"]
def core.sync.atomic.AtomicU8Align1U8.fetch_add (a : core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) (v : Std.U8) (o : core.sync.atomic.Ordering) : Result Std.U8 := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u8, core::sync::atomic::private::Align1<u8>>}::fetch_sub"]
def core.sync.atomic.AtomicU8Align1U8.fetch_sub (a : core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) (v : Std.U8) (o : core.sync.atomic.Ordering) : Result Std.U8 := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u8, core::sync::atomic::private::Align1<u8>>}::swap"]
def core.sync.atomic.AtomicU8Align1U8.swap (a : core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) (v : Std.U8) (o : core.sync.atomic.Ordering) : Result Std.U8 := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u8, core::sync::atomic::private::Align1<u8>>}::compare_exchange"]
def core.sync.atomic.AtomicU8Align1U8.compare_exchange (a : core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) (c n : Std.U8) (s f : core.sync.atomic.Ordering) : Result (core.result.Result Std.U8 Std.U8) := aCas (T := Std.U8) (S := core.sync.atomic.private.Align1 Std.U8) a c n s f
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u16, core::sync::atomic::private::Align2<u16>>}::new"]
def core.sync.atomic.AtomicU16Align2U16.new (v : Std.U16) : Result (core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) := Aeneas.Std.Result.ok v
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u16, core::sync::atomic::private::Align2<u16>>}::load"]
def core.sync.atomic.AtomicU16Align2U16.load (a : core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) (o : core.sync.atomic.Ordering) : Result Std.U16 := aLoad a o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u16, core::sync::atomic::private::Align2<u16>>}::store"]
def core.sync.atomic.AtomicU16Align2U16.store (a : core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) (v : Std.U16) (o : core.sync.atomic.Ordering) : Result Unit := aStore a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u16, core::sync::atomic::private::Align2<u16>>}::fetch_add"]
def core.sync.atomic.AtomicU16Align2U16.fetch_add (a : core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) (v : Std.U16) (o : core.sync.atomic.Ordering) : Result Std.U16 := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u16, core::sync::atomic::private::Align2<u16>>}::fetch_sub"]
def core.sync.atomic.AtomicU16Align2U16.fetch_sub (a : core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) (v : Std.U16) (o : core.sync.atomic.Ordering) : Result Std.U16 := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u16, core::sync::atomic::private::Align2<u16>>}::swap"]
def core.sync.atomic.AtomicU16Align2U16.swap (a : core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) (v : Std.U16) (o : core.sync.atomic.Ordering) : Result Std.U16 := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u16, core::sync::atomic::private::Align2<u16>>}::compare_exchange"]
def core.sync.atomic.AtomicU16Align2U16.compare_exchange (a : core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) (c n : Std.U16) (s f : core.sync.atomic.Ordering) : Result (core.result.Result Std.U16 Std.U16) := aCas (T := Std.U16) (S := core.sync.atomic.private.Align2 Std.U16) a c n s f
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u32, core::sync::atomic::private::Align4<u32>>}::new"]
def core.sync.atomic.AtomicU32Align4U32.new (v : Std.U32) : Result (core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) := Aeneas.Std.Result.ok v
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u32, core::sync::atomic::private::Align4<u32>>}::load"]
def core.sync.atomic.AtomicU32Align4U32.load (a : core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) (o : core.sync.atomic.Ordering) : Result Std.U32 := aLoad a o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u32, core::sync::atomic::private::Align4<u32>>}::store"]
def core.sync.atomic.AtomicU32Align4U32.store (a : core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) (v : Std.U32) (o : core.sync.atomic.Ordering) : Result Unit := aStore a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u32, core::sync::atomic::private::Align4<u32>>}::fetch_add"]
def core.sync.atomic.AtomicU32Align4U32.fetch_add (a : core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) (v : Std.U32) (o : core.sync.atomic.Ordering) : Result Std.U32 := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u32, core::sync::atomic::private::Align4<u32>>}::fetch_sub"]
def core.sync.atomic.AtomicU32Align4U32.fetch_sub (a : core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) (v : Std.U32) (o : core.sync.atomic.Ordering) : Result Std.U32 := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u32, core::sync::atomic::private::Align4<u32>>}::swap"]
def core.sync.atomic.AtomicU32Align4U32.swap (a : core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) (v : Std.U32) (o : core.sync.atomic.Ordering) : Result Std.U32 := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u32, core::sync::atomic::private::Align4<u32>>}::compare_exchange"]
def core.sync.atomic.AtomicU32Align4U32.compare_exchange (a : core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) (c n : Std.U32) (s f : core.sync.atomic.Ordering) : Result (core.result.Result Std.U32 Std.U32) := aCas (T := Std.U32) (S := core.sync.atomic.private.Align4 Std.U32) a c n s f
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u64, core::sync::atomic::private::Align8<u64>>}::new"]
def core.sync.atomic.AtomicU64Align8U64.new (v : Std.U64) : Result (core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) := Aeneas.Std.Result.ok v
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u64, core::sync::atomic::private::Align8<u64>>}::load"]
def core.sync.atomic.AtomicU64Align8U64.load (a : core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) (o : core.sync.atomic.Ordering) : Result Std.U64 := aLoad a o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u64, core::sync::atomic::private::Align8<u64>>}::store"]
def core.sync.atomic.AtomicU64Align8U64.store (a : core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) (v : Std.U64) (o : core.sync.atomic.Ordering) : Result Unit := aStore a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u64, core::sync::atomic::private::Align8<u64>>}::fetch_add"]
def core.sync.atomic.AtomicU64Align8U64.fetch_add (a : core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) (v : Std.U64) (o : core.sync.atomic.Ordering) : Result Std.U64 := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u64, core::sync::atomic::private::Align8<u64>>}::fetch_sub"]
def core.sync.atomic.AtomicU64Align8U64.fetch_sub (a : core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) (v : Std.U64) (o : core.sync.atomic.Ordering) : Result Std.U64 := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u64, core::sync::atomic::private::Align8<u64>>}::swap"]
def core.sync.atomic.AtomicU64Align8U64.swap (a : core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) (v : Std.U64) (o : core.sync.atomic.Ordering) : Result Std.U64 := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<u64, core::sync::atomic::private::Align8<u64>>}::compare_exchange"]
def core.sync.atomic.AtomicU64Align8U64.compare_exchange (a : core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) (c n : Std.U64) (s f : core.sync.atomic.Ordering) : Result (core.result.Result Std.U64 Std.U64) := aCas (T := Std.U64) (S := core.sync.atomic.private.Align8 Std.U64) a c n s f
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<usize, core::sync::atomic::private::Align8<usize>>}::new"]
def core.sync.atomic.AtomicUsizeAlign8Usize.new (v : Std.Usize) : Result (core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) := Aeneas.Std.Result.ok v
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<usize, core::sync::atomic::private::Align8<usize>>}::load"]
def core.sync.atomic.AtomicUsizeAlign8Usize.load (a : core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) (o : core.sync.atomic.Ordering) : Result Std.Usize := aLoad a o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<usize, core::sync::atomic::private::Align8<usize>>}::store"]
def core.sync.atomic.AtomicUsizeAlign8Usize.store (a : core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) (v : Std.Usize) (o : core.sync.atomic.Ordering) : Result Unit := aStore a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<usize, core::sync::atomic::private::Align8<usize>>}::fetch_add"]
def core.sync.atomic.AtomicUsizeAlign8Usize.fetch_add (a : core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) (v : Std.Usize) (o : core.sync.atomic.Ordering) : Result Std.Usize := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<usize, core::sync::atomic::private::Align8<usize>>}::fetch_sub"]
def core.sync.atomic.AtomicUsizeAlign8Usize.fetch_sub (a : core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) (v : Std.Usize) (o : core.sync.atomic.Ordering) : Result Std.Usize := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<usize, core::sync::atomic::private::Align8<usize>>}::swap"]
def core.sync.atomic.AtomicUsizeAlign8Usize.swap (a : core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) (v : Std.Usize) (o : core.sync.atomic.Ordering) : Result Std.Usize := aRmw a v o
@[rust_fun "core::sync::atomic::{core::sync::atomic::Atomic<usize, core::sync::atomic::private::Align8<usize>>}::compare_exchange"]
def core.sync.atomic.AtomicUsizeAlign8Usize.compare_exchange (a : core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) (c n : Std.Usize) (s f : core.sync.atomic.Ordering) : Result (core.result.Result Std.Usize Std.Usize) := aCas (T := Std.Usize) (S := core.sync.atomic.private.Align8 Std.Usize) a c n s f

@[step] theorem core.sync.atomic.AtomicBoolAlign1U8.new_spec (v : Bool) : core.sync.atomic.AtomicBoolAlign1U8.new v ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicBoolAlign1U8.new]
@[step] theorem core.sync.atomic.AtomicBoolAlign1U8.load_spec (a : core.sync.atomic.Atomic Bool (core.sync.atomic.private.Align1 Std.U8)) (o : core.sync.atomic.Ordering) (h : loadOk o = true) : core.sync.atomic.AtomicBoolAlign1U8.load a o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicBoolAlign1U8.load, aLoad, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicBoolAlign1U8.store_spec (a : core.sync.atomic.Atomic Bool (core.sync.atomic.private.Align1 Std.U8)) (v : Bool) (o : core.sync.atomic.Ordering) (h : storeOk o = true) : core.sync.atomic.AtomicBoolAlign1U8.store a v o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicBoolAlign1U8.store, aStore, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicBoolAlign1U8.swap_spec (a : core.sync.atomic.Atomic Bool (core.sync.atomic.private.Align1 Std.U8)) (v : Bool) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicBoolAlign1U8.swap a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicBoolAlign1U8.swap, aRmw]
@[step] theorem core.sync.atomic.AtomicU8Align1U8.new_spec (v : Std.U8) : core.sync.atomic.AtomicU8Align1U8.new v ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU8Align1U8.new]
@[step] theorem core.sync.atomic.AtomicU8Align1U8.load_spec (a : core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) (o : core.sync.atomic.Ordering) (h : loadOk o = true) : core.sync.atomic.AtomicU8Align1U8.load a o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicU8Align1U8.load, aLoad, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicU8Align1U8.store_spec (a : core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) (v : Std.U8) (o : core.sync.atomic.Ordering) (h : storeOk o = true) : core.sync.atomic.AtomicU8Align1U8.store a v o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicU8Align1U8.store, aStore, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicU8Align1U8.fetch_add_spec (a : core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) (v : Std.U8) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicU8Align1U8.fetch_add a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU8Align1U8.fetch_add, aRmw]
@[step] theorem core.sync.atomic.AtomicU8Align1U8.fetch_sub_spec (a : core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) (v : Std.U8) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicU8Align1U8.fetch_sub a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU8Align1U8.fetch_sub, aRmw]
@[step] theorem core.sync.atomic.AtomicU8Align1U8.swap_spec (a : core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) (v : Std.U8) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicU8Align1U8.swap a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU8Align1U8.swap, aRmw]
@[step] theorem core.sync.atomic.AtomicU8Align1U8.compare_exchange_spec (a : core.sync.atomic.Atomic Std.U8 (core.sync.atomic.private.Align1 Std.U8)) (c n : Std.U8) (s f : core.sync.atomic.Ordering) (h : loadOk f = true) : core.sync.atomic.AtomicU8Align1U8.compare_exchange a c n s f ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicU8Align1U8.compare_exchange, aCas, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicU16Align2U16.new_spec (v : Std.U16) : core.sync.atomic.AtomicU16Align2U16.new v ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU16Align2U16.new]
@[step] theorem core.sync.atomic.AtomicU16Align2U16.load_spec (a : core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) (o : core.sync.atomic.Ordering) (h : loadOk o = true) : core.sync.atomic.AtomicU16Align2U16.load a o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicU16Align2U16.load, aLoad, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicU16Align2U16.store_spec (a : core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) (v : Std.U16) (o : core.sync.atomic.Ordering) (h : storeOk o = true) : core.sync.atomic.AtomicU16Align2U16.store a v o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicU16Align2U16.store, aStore, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicU16Align2U16.fetch_add_spec (a : core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) (v : Std.U16) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicU16Align2U16.fetch_add a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU16Align2U16.fetch_add, aRmw]
@[step] theorem core.sync.atomic.AtomicU16Align2U16.fetch_sub_spec (a : core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) (v : Std.U16) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicU16Align2U16.fetch_sub a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU16Align2U16.fetch_sub, aRmw]
@[step] theorem core.sync.atomic.AtomicU16Align2U16.swap_spec (a : core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) (v : Std.U16) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicU16Align2U16.swap a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU16Align2U16.swap, aRmw]
@[step] theorem core.sync.atomic.AtomicU16Align2U16.compare_exchange_spec (a : core.sync.atomic.Atomic Std.U16 (core.sync.atomic.private.Align2 Std.U16)) (c n : Std.U16) (s f : core.sync.atomic.Ordering) (h : loadOk f = true) : core.sync.atomic.AtomicU16Align2U16.compare_exchange a c n s f ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicU16Align2U16.compare_exchange, aCas, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicU32Align4U32.new_spec (v : Std.U32) : core.sync.atomic.AtomicU32Align4U32.new v ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU32Align4U32.new]
@[step] theorem core.sync.atomic.AtomicU32Align4U32.load_spec (a : core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) (o : core.sync.atomic.Ordering) (h : loadOk o = true) : core.sync.atomic.AtomicU32Align4U32.load a o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicU32Align4U32.load, aLoad, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicU32Align4U32.store_spec (a : core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) (v : Std.U32) (o : core.sync.atomic.Ordering) (h : storeOk o = true) : core.sync.atomic.AtomicU32Align4U32.store a v o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicU32Align4U32.store, aStore, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicU32Align4U32.fetch_add_spec (a : core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) (v : Std.U32) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicU32Align4U32.fetch_add a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU32Align4U32.fetch_add, aRmw]
@[step] theorem core.sync.atomic.AtomicU32Align4U32.fetch_sub_spec (a : core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) (v : Std.U32) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicU32Align4U32.fetch_sub a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU32Align4U32.fetch_sub, aRmw]
@[step] theorem core.sync.atomic.AtomicU32Align4U32.swap_spec (a : core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) (v : Std.U32) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicU32Align4U32.swap a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU32Align4U32.swap, aRmw]
@[step] theorem core.sync.atomic.AtomicU32Align4U32.compare_exchange_spec (a : core.sync.atomic.Atomic Std.U32 (core.sync.atomic.private.Align4 Std.U32)) (c n : Std.U32) (s f : core.sync.atomic.Ordering) (h : loadOk f = true) : core.sync.atomic.AtomicU32Align4U32.compare_exchange a c n s f ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicU32Align4U32.compare_exchange, aCas, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicU64Align8U64.new_spec (v : Std.U64) : core.sync.atomic.AtomicU64Align8U64.new v ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU64Align8U64.new]
@[step] theorem core.sync.atomic.AtomicU64Align8U64.load_spec (a : core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) (o : core.sync.atomic.Ordering) (h : loadOk o = true) : core.sync.atomic.AtomicU64Align8U64.load a o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicU64Align8U64.load, aLoad, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicU64Align8U64.store_spec (a : core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) (v : Std.U64) (o : core.sync.atomic.Ordering) (h : storeOk o = true) : core.sync.atomic.AtomicU64Align8U64.store a v o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicU64Align8U64.store, aStore, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicU64Align8U64.fetch_add_spec (a : core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) (v : Std.U64) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicU64Align8U64.fetch_add a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU64Align8U64.fetch_add, aRmw]
@[step] theorem core.sync.atomic.AtomicU64Align8U64.fetch_sub_spec (a : core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) (v : Std.U64) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicU64Align8U64.fetch_sub a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU64Align8U64.fetch_sub, aRmw]
@[step] theorem core.sync.atomic.AtomicU64Align8U64.swap_spec (a : core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) (v : Std.U64) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicU64Align8U64.swap a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicU64Align8U64.swap, aRmw]
@[step] theorem core.sync.atomic.AtomicU64Align8U64.compare_exchange_spec (a : core.sync.atomic.Atomic Std.U64 (core.sync.atomic.private.Align8 Std.U64)) (c n : Std.U64) (s f : core.sync.atomic.Ordering) (h : loadOk f = true) : core.sync.atomic.AtomicU64Align8U64.compare_exchange a c n s f ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicU64Align8U64.compare_exchange, aCas, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicUsizeAlign8Usize.new_spec (v : Std.Usize) : core.sync.atomic.AtomicUsizeAlign8Usize.new v ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicUsizeAlign8Usize.new]
@[step] theorem core.sync.atomic.AtomicUsizeAlign8Usize.load_spec (a : core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) (o : core.sync.atomic.Ordering) (h : loadOk o = true) : core.sync.atomic.AtomicUsizeAlign8Usize.load a o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicUsizeAlign8Usize.load, aLoad, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicUsizeAlign8Usize.store_spec (a : core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) (v : Std.Usize) (o : core.sync.atomic.Ordering) (h : storeOk o = true) : core.sync.atomic.AtomicUsizeAlign8Usize.store a v o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicUsizeAlign8Usize.store, aStore, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.AtomicUsizeAlign8Usize.fetch_add_spec (a : core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) (v : Std.Usize) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicUsizeAlign8Usize.fetch_add a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicUsizeAlign8Usize.fetch_add, aRmw]
@[step] theorem core.sync.atomic.AtomicUsizeAlign8Usize.fetch_sub_spec (a : core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) (v : Std.Usize) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicUsizeAlign8Usize.fetch_sub a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicUsizeAlign8Usize.fetch_sub, aRmw]
@[step] theorem core.sync.atomic.AtomicUsizeAlign8Usize.swap_spec (a : core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) (v : Std.Usize) (o : core.sync.atomic.Ordering) : core.sync.atomic.AtomicUsizeAlign8Usize.swap a v o ⦃ _ => True ⦄ := by simp [core.sync.atomic.AtomicUsizeAlign8Usize.swap, aRmw]
@[step] theorem core.sync.atomic.AtomicUsizeAlign8Usize.compare_exchange_spec (a : core.sync.atomic.Atomic Std.Usize (core.sync.atomic.private.Align8 Std.Usize)) (c n : Std.Usize) (s f : core.sync.atomic.Ordering) (h : loadOk f = true) : core.sync.atomic.AtomicUsizeAlign8Usize.compare_exchange a c n s f ⦃ _ => True ⦄ := by simp only [core.sync.atomic.AtomicUsizeAlign8Usize.compare_exchange, aCas, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.fence_spec (o : core.sync.atomic.Ordering) (h : fenceOk o = true) : core.sync.atomic.fence o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.fence, h, if_true, WP.spec_ok]
@[step] theorem core.sync.atomic.compiler_fence_spec (o : core.sync.atomic.Ordering) (h : fenceOk o = true) : core.sync.atomic.compiler_fence o ⦃ _ => True ⦄ := by simp only [core.sync.atomic.compiler_fence, h, if_true, WP.spec_ok]

/-! Batch 5: narrowing conversions, map_or, last, Vec::remove, must_use. -/

@[rust_fun
  "core::convert::num::{core::convert::TryFrom<u64, u32, core::num::error::TryFromIntError>}::try_from"]
def U32.Insts.CoreConvertTryFromU64TryFromIntError.try_from (x : Std.U64) :
    Result (core.result.Result Std.U32 core.num.error.TryFromIntError) :=
  core.num.tryFromUScalar .U32 x
@[rust_fun
  "core::convert::num::{core::convert::TryFrom<u64, u8, core::num::error::TryFromIntError>}::try_from"]
def U8.Insts.CoreConvertTryFromU64TryFromIntError.try_from (x : Std.U64) :
    Result (core.result.Result Std.U8 core.num.error.TryFromIntError) :=
  core.num.tryFromUScalar .U8 x
@[rust_fun
  "core::convert::num::ptr_try_from_impls::{core::convert::TryFrom<usize, u8, core::num::error::TryFromIntError>}::try_from"]
def U8.Insts.CoreConvertTryFromUsizeTryFromIntError.try_from (x : Std.Usize) :
    Result (core.result.Result Std.U8 core.num.error.TryFromIntError) :=
  core.num.tryFromUScalar .U8 x

@[rust_fun "core::option::{core::option::Option<@T>}::map_or"]
def core.option.Option.map_or {T U F : Type} (inst : core.ops.function.FnOnce F T U)
    (o : Option T) (d : U) (f : F) : Result U :=
  match o with
  | none => Aeneas.Std.Result.ok d
  | some t => inst.call_once f t

@[rust_fun "core::slice::{[@T]}::last"]
def core.slice.Slice.last {T : Type} (s : Slice T) : Result (Option T) :=
  Aeneas.Std.Result.ok s.val.getLast?

/-- `last_mut`: the last element, and the slice with it written back. -/
@[rust_fun "core::slice::{[@T]}::last_mut"]
def core.slice.Slice.last_mut {T : Type} (s : Slice T) :
    Result ((Option T) × (Option T → Slice T)) :=
  Aeneas.Std.Result.ok (s.val.getLast?, fun o =>
    match o with
    | some v => if 0 < s.val.length then Slice.setAtNat s (s.val.length - 1) v else s
    | none => s)

/-- `Vec::remove`: the element at `i` and the vector without it; Rust panics
    when `i` is not below the length. -/
@[rust_fun "alloc::vec::{alloc::vec::Vec<@T>}::remove"]
def alloc.vec.Vec.remove {T : Type} (_A : Type) (v : alloc.vec.Vec T) (i : Std.Usize) :
    Result (T × (alloc.vec.Vec T)) :=
  if h : i.val < v.val.length then
    Aeneas.Std.Result.ok (v.val[i.val]'h,
      ⟨v.val.eraseIdx i.val, by have := v.property; simp [List.length_eraseIdx, h]; omega⟩)
  else .fail .panic

def Pair.Insts.CoreCmpPartialEqPair.ne {U T : Type} (i1 : core.cmp.PartialEq U U)
    (i2 : core.cmp.PartialEq T T) (a b : U × T) : Result Bool := do
  let e ← Pair.Insts.CoreCmpPartialEqPair.eq i1 i2 a b
  Aeneas.Std.Result.ok (!e)

def core.option.OptionShared0T.cloned {T : Type} (inst : core.clone.Clone T) (o : Option T) :
    Result (Option T) :=
  match o with
  | none => Aeneas.Std.Result.ok none
  | some t => do let c ← inst.clone t; Aeneas.Std.Result.ok (some c)

/-- `split_last`: the last element and the slice before it, if any. -/
def core.slice.Slice.split_last {T : Type} (s : Slice T) : Result (Option (T × (Slice T))) :=
  match h : s.val.getLast? with
  | none => Aeneas.Std.Result.ok none
  | some t => Aeneas.Std.Result.ok (some (t, ⟨s.val.dropLast, by
      have := s.property; simp only [List.length_dropLast]; omega⟩))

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

/-- `u64::count_ones`: the number of set bits. -/
def core.num.U64.count_ones (x : Std.U64) : Result Std.U32 :=
  Aeneas.Std.Result.ok ⟨BitVec.ofNat 32 ((List.range 64).countP (fun i => x.val.testBit i))⟩

/-- `mem::take`: the value, and the default of the type left in its place. -/
def core.mem.take {T : Type} (inst : core.default.Default T) (x : T) : Result (T × T) := do
  let d ← inst.default
  Aeneas.Std.Result.ok (x, d)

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

def core.mem.drop {T : Type} (_ : T) : Result Unit := Aeneas.Std.Result.ok ()

def Array.Insts.CoreSliceSlicePattern.as_slice {T : Type} {N : Std.Usize} (a : Array T N) :
    Result (Slice T) := Aeneas.Std.Result.ok a.to_slice

/-- `Vec<T> == [U]`: equal lengths and equal elements, compared front to back. -/
def alloc.vec.Vec.Insts.CoreCmpPartialEqSlice.eq {T U : Type} (_A : Type)
    (inst : core.cmp.PartialEq T U) (v : alloc.vec.Vec T) (s : Slice U) : Result Bool :=
  if v.val.length = s.val.length then NonosExtraction.Std.listEq inst v.val s.val
  else Aeneas.Std.Result.ok false

/-! `s[..]`: the full range of a slice is the slice itself. -/

def core.ops.range.RangeFull.Insts.CoreSliceIndexSliceIndexSliceSlice.get {T : Type}
    (_ : Unit) (s : Slice T) : Result (Option (Slice T)) :=
  Aeneas.Std.Result.ok (some s)

def core.ops.range.RangeFull.Insts.CoreSliceIndexSliceIndexSliceSlice.get_mut {T : Type}
    (_ : Unit) (s : Slice T) :
    Result ((Option (Slice T)) × (Option (Slice T) → Slice T)) :=
  Aeneas.Std.Result.ok (some s, fun o => o.getD s)

def core.ops.range.RangeFull.Insts.CoreSliceIndexSliceIndexSliceSlice.get_unchecked {T : Type}
    (_ : Unit) (p : ConstRawPtr (Slice T)) : Result (ConstRawPtr (Slice T)) :=
  Aeneas.Std.Result.ok p

def core.ops.range.RangeFull.Insts.CoreSliceIndexSliceIndexSliceSlice.get_unchecked_mut
    {T : Type} (_ : Unit) (p : MutRawPtr (Slice T)) :
    Result (MutRawPtr (Slice T)) :=
  Aeneas.Std.Result.ok p

def core.ops.range.RangeFull.Insts.CoreSliceIndexSliceIndexSliceSlice.index {T : Type}
    (_ : Unit) (s : Slice T) : Result (Slice T) :=
  Aeneas.Std.Result.ok s

def core.ops.range.RangeFull.Insts.CoreSliceIndexSliceIndexSliceSlice.index_mut {T : Type}
    (_ : Unit) (s : Slice T) : Result ((Slice T) × (Slice T → Slice T)) :=
  Aeneas.Std.Result.ok (s, fun t => t)

@[rust_fun "core::hint::must_use"]
def core.hint.must_use {T : Type} (x : T) : Result T := Aeneas.Std.Result.ok x

@[step] theorem U32.Insts.CoreConvertTryFromU64TryFromIntError.try_from_spec (x : Std.U64) :
    U32.Insts.CoreConvertTryFromU64TryFromIntError.try_from x ⦃ _ => True ⦄ := by
  unfold U32.Insts.CoreConvertTryFromU64TryFromIntError.try_from core.num.tryFromUScalar
  split <;> simp
@[step] theorem U8.Insts.CoreConvertTryFromU64TryFromIntError.try_from_spec (x : Std.U64) :
    U8.Insts.CoreConvertTryFromU64TryFromIntError.try_from x ⦃ _ => True ⦄ := by
  unfold U8.Insts.CoreConvertTryFromU64TryFromIntError.try_from core.num.tryFromUScalar
  split <;> simp
@[step] theorem U8.Insts.CoreConvertTryFromUsizeTryFromIntError.try_from_spec (x : Std.Usize) :
    U8.Insts.CoreConvertTryFromUsizeTryFromIntError.try_from x ⦃ _ => True ⦄ := by
  unfold U8.Insts.CoreConvertTryFromUsizeTryFromIntError.try_from core.num.tryFromUScalar
  split <;> simp
@[step] theorem core.option.Option.map_or_spec {T U F : Type}
    (inst : core.ops.function.FnOnce F T U) (o : Option T) (d : U) (f : F)
    (h : ∀ t, inst.call_once f t ⦃ _ => True ⦄) :
    core.option.Option.map_or inst o d f ⦃ _ => True ⦄ := by
  unfold core.option.Option.map_or
  match o with
  | none => simp
  | some t => exact h t
@[step] theorem core.slice.Slice.last_spec {T : Type} (s : Slice T) :
    core.slice.Slice.last s ⦃ _ => True ⦄ := by simp [core.slice.Slice.last]
@[step] theorem core.slice.Slice.last_mut_spec {T : Type} (s : Slice T) :
    core.slice.Slice.last_mut s ⦃ _ => True ⦄ := by simp [core.slice.Slice.last_mut]
@[step] theorem alloc.vec.Vec.remove_spec {T : Type} (A : Type) (v : alloc.vec.Vec T)
    (i : Std.Usize) (h : i.val < v.val.length) :
    alloc.vec.Vec.remove A v i ⦃ _ => True ⦄ := by
  simp [alloc.vec.Vec.remove, h]
@[step] theorem core.hint.must_use_spec {T : Type} (x : T) :
    core.hint.must_use x ⦃ _ => True ⦄ := by simp [core.hint.must_use]
/-- `str::as_bytes`: a string is its UTF-8 bytes. -/
@[rust_fun "core::str::{str}::as_bytes"]
def core.str.Str.as_bytes (s : Str) : Result (Slice Std.U8) := Aeneas.Std.Result.ok s
@[step] theorem core.str.Str.as_bytes_spec (s : Str) :
    core.str.Str.as_bytes s ⦃ _ => True ⦄ := by simp [core.str.Str.as_bytes]
