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

//! Two checks on one member of an image before it is placed: whether its tar
//! carries the program a market policy names, and whether it fits the heap.

use alloc::string::String;
use alloc::vec::Vec;

use super::super::{timing, Why};
use super::run::say;

/// Whether a member's tar carries the program `want` names (bound.rs).
pub(super) fn carries_program(tar: &[u8], want: &[u8; 32]) -> bool {
    let all = super::super::tar::entries(tar);
    let pairs: Vec<(&[u8], &[u8])> = all.iter().map(|e| (e.name.as_slice(), e.body)).collect();
    timing::verifying(|| super::bound::carries(&pairs, want, |b| *blake3::hash(b).as_bytes()))
}

/// Whether `member` can be placed in the heap left; when not, the install
/// ends as UNPACK_MEMORY, naming it, before any of it is read.
pub(super) fn fits(member: &nonos_app_image::Member, chunk: u32) -> Result<(), Why> {
    let need = super::room::needs(member.raw, chunk);
    let h = nonos_libc::heap_stats();
    if need <= h.size.saturating_sub(h.used) as u64 {
        return Ok(());
    }
    let name = String::from_utf8_lossy(member.name);
    say(&alloc::format!("not enough memory to place {name} ({need} bytes)"));
    Err(Why::UNPACK_MEMORY)
}
