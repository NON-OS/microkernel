/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Negation of an unsigned word modulo two to the width, `wrapping_neg`, which kernel
code calls and Aeneas does not model: the word `0 - x` modulo two to the
width, the behaviour the Rust standard library documents. The shared
library (External.lean) imports this file, and module extraction takes
these definitions from it in place of an axiom per module.
-/
import Aeneas
open Aeneas Aeneas.Std Result

/-- `u8::wrapping_neg`: `0 - x` modulo `2^8`. -/
@[rust_fun "core::num::{u8}::wrapping_neg"]
def core.num.U8.wrapping_neg (x : Std.U8) : Result Std.U8 := ok ⟨-x.bv⟩

/-- `u32::wrapping_neg`: `0 - x` modulo `2^32`. -/
@[rust_fun "core::num::{u32}::wrapping_neg"]
def core.num.U32.wrapping_neg (x : Std.U32) : Result Std.U32 := ok ⟨-x.bv⟩

/-- `u64::wrapping_neg`: `0 - x` modulo `2^64`. -/
@[rust_fun "core::num::{u64}::wrapping_neg"]
def core.num.U64.wrapping_neg (x : Std.U64) : Result Std.U64 := ok ⟨-x.bv⟩

@[step] theorem core.num.U8.wrapping_neg_spec (x : Std.U8) :
    core.num.U8.wrapping_neg x ⦃ r => r = ⟨-x.bv⟩ ⦄ := by simp [core.num.U8.wrapping_neg]

@[step] theorem core.num.U32.wrapping_neg_spec (x : Std.U32) :
    core.num.U32.wrapping_neg x ⦃ r => r = ⟨-x.bv⟩ ⦄ := by simp [core.num.U32.wrapping_neg]

@[step] theorem core.num.U64.wrapping_neg_spec (x : Std.U64) :
    core.num.U64.wrapping_neg x ⦃ r => r = ⟨-x.bv⟩ ⦄ := by simp [core.num.U64.wrapping_neg]
