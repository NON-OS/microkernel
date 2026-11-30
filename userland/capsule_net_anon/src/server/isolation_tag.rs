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

//! A caller's tag for its own streams, as the isolation key keeps it
//! (circuit/isolation.rs).

extern crate alloc;

use crate::circuit::isolation::{Isolation, NO_TAG, TAG_BYTES};
use crate::crypto::sha256_software as sha256;

/// Kept apart from every other SHA-256 this capsule takes.
const DOMAIN: &[u8] = b"nonos.anon.isolation.v1\0";

/// The key of a stream `pid` asks for with the tag `given`: the pid alone
/// when the tag is empty, otherwise the pid and the first sixteen bytes of a
/// SHA-256 over the tag. The pid is the kernel's, never the caller's.
pub fn key(pid: u32, given: &[u8]) -> Isolation {
    if given.is_empty() {
        return Isolation::of_pid(pid);
    }
    let mut input = alloc::vec::Vec::with_capacity(DOMAIN.len() + given.len());
    input.extend_from_slice(DOMAIN);
    input.extend_from_slice(given);
    let digest = sha256(&input);
    let mut tag = NO_TAG;
    tag.copy_from_slice(&digest[..TAG_BYTES]);
    Isolation { pid, tag }
}
