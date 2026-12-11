/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which reserved ranges the broker takes off the wire, on the extracted code of
`src/hardware/broker/reserved/wire.rs`.

A platform capsule hands the broker the ranges firmware reserves, and the
broker keeps every claim out of them. A range that wrapped past the top of
the address space, or a port range past the 64 Ki ports, would read as small
and leave the real reservation unguarded. The theorem: `valid` accepts a range
exactly when it is not empty, its end does not wrap, and it is either memory
or a port range that ends within the 65536 ports.
-/

import NonosExtraction.ModHardwareBrokerReservedWire.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_reserved_wire

set_option linter.hashCommand false

namespace NonosExtraction.ReservedValid

/-- **A range is valid exactly when non-empty, unwrapped, and in its space.** -/
theorem valid_iff (r : hardware.broker.reserved.wire.Reservation) :
    hardware.broker.reserved.wire.Reservation.valid r = ok true ↔
      r.len.val ≠ 0 ∧ r.base.val + r.len.val < 2 ^ 64 ∧
        (r.space.val = 2 ∨ (r.space.val = 1 ∧ r.base.val + r.len.val ≤ 65536)) := by
  have hmax : U64.max = 2 ^ 64 - 1 := by rw [U64.max_eq]; rfl
  have h1 := U64.checked_add_bv_spec r.base r.len
  unfold hardware.broker.reserved.wire.Reservation.valid
  simp only [lift, bind_tc_ok]
  cases hc : U64.checked_add r.base r.len with
  | none =>
    rw [hc] at h1; rw [hmax] at h1
    constructor
    · intro h; cases h
    · rintro ⟨-, h, -⟩; omega
  | some e =>
    rw [hc] at h1
    obtain ⟨-, hev, -⟩ := h1
    have hfit : r.base.val + r.len.val < 2 ^ 64 := by rw [← hev]; exact e.bv.isLt
    have h2 : (2#u8 : Std.U8).val = 2 := rfl
    have h1' : (1#u8 : Std.U8).val = 1 := rfl
    have hP : (65536#u64 : Std.U64).val = 65536 := rfl
    have h0 : (0#u64 : Std.U64).val = 0 := rfl
    simp only [hardware.broker.reserved.wire.MEMORY, hardware.broker.reserved.wire.IO,
      hardware.broker.reserved.wire.PORTS, UScalar.eq_equiv, UScalar.le_equiv, h2, h1', hP,
      ne_eq]
    by_cases s2 : r.space.val = 2 <;> by_cases s1 : r.space.val = 1 <;>
      by_cases he : e.val ≤ 65536 <;> by_cases hl : r.len.val = 0 <;>
      simp [s2, s1, he, hl, UScalar.eq_equiv, h0] <;> omega

#print axioms NonosExtraction.ReservedValid.valid_iff

end NonosExtraction.ReservedValid
