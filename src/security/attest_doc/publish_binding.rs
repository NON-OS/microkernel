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

//! The qualifying data of a publish quote (ADR 0003): the head of the
//! receipt and the developer key, under a context of its own. A quote made
//! for another receipt, another key or another purpose carries another
//! value. nsh_attest compiles this file, so the verifier recomputes what
//! the kernel handed the TPM.

/// The context of the qualifying data: no other binding hashes under it.
pub const PUB_CONTEXT: &[u8] = b"nonos.attest.publish.v1";

/// `BLAKE3(context | head | app_key)`. Both inputs are 32 bytes, so no
/// length is needed between them.
pub fn qualifying(head: &[u8; 32], app_key: &[u8; 32]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(PUB_CONTEXT);
    h.update(head);
    h.update(app_key);
    *h.finalize().as_bytes()
}
