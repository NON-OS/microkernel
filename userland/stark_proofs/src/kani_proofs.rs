// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Kani proof harnesses for the nonos-stark attestation parser. A model checker
//! proves these over every input up to each harness bound, which its name
//! states, not sampled cases. Compiled only under Kani, so ordinary builds and
//! `cargo test` ignore this module. The spawn gate of the kernel does not link this
//! parser: its v4 gates link nox_verify (NKA-2026-150).

use crate::crypto::stark::air::deserialize_proof_ext;

// The proof-ext deserializer never panics or executes UB on any input of up
// to 24 bytes: the bound, not every byte sequence. Twenty-four bytes reach the
// header reads and the bounds arithmetic in `take` (including the checked
// add) before the digest reads fail closed. This parser is the nonos-stark
// those of crate; the v4 gates link of the kernel nox_verify instead (NKA-2026-150).
#[kani::proof]
#[kani::unwind(3)]
fn deserialize_proof_ext_is_total_up_to_24_bytes() {
    let data: [u8; 24] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= 24);
    let _ = deserialize_proof_ext(&data[..len]);
}

// The empty and one-byte trailers are the degenerate inputs a hostile capsule
// can ship; the parser refuses them without touching memory it does not own.
#[kani::proof]
fn deserialize_proof_ext_is_total_up_to_1_byte() {
    let data: [u8; 1] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= 1);
    let _ = deserialize_proof_ext(&data[..len]);
}
