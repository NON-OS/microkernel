/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The two volatile primitives of the kernel, `volatile_read` and `volatile_write` in
`src/crypto/util/constant_time/barriers.rs`. Their bodies build a raw pointer
from a reference, which Aeneas does not translate, so every module crate
treats them as opaque (`opaque` in verification/extraction/modules.json) and
takes these definitions in place of an axiom.

Each is the effect of the function as the Rust reference states it for a pointer
made from a live reference: `read_volatile` returns the value there and
`write_volatile` leaves `val` there. What a volatile access adds, that the
compiler neither removes nor merges it, is a property of the machine code and
not of the value; it is stated in verification/ASSUMPTIONS.md as
`stated:volatile`, not proved here.
-/
import Aeneas
open Aeneas Aeneas.Std Result

/-- `volatile_read(val)`: the value `val` refers to. -/
def crypto.util.constant_time.barriers.volatile_read
    {T : Type} (_ : core.marker.Copy T) (v : T) : Result T := ok v

/-- `volatile_write(dst, val)`: `dst` holds `val` afterwards. Aeneas returns
    the new value of the `&mut` argument. -/
def crypto.util.constant_time.barriers.volatile_write
    {T : Type} (_dst : T) (val : T) : Result T := ok val

@[step] theorem crypto.util.constant_time.barriers.volatile_read_spec
    {T : Type} (c : core.marker.Copy T) (v : T) :
    crypto.util.constant_time.barriers.volatile_read c v ⦃ r => r = v ⦄ := by
  simp [crypto.util.constant_time.barriers.volatile_read]

@[step] theorem crypto.util.constant_time.barriers.volatile_write_spec
    {T : Type} (d val : T) :
    crypto.util.constant_time.barriers.volatile_write d val ⦃ r => r = val ⦄ := by
  simp [crypto.util.constant_time.barriers.volatile_write]
