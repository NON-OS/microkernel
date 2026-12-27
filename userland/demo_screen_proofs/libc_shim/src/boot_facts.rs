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

//! What the loader handed over about the rollback check, as the scene has it;
//! the record and its reader are the files of the libc.

#[path = "../../../libc/src/boot_facts/record.rs"]
mod record;

pub use record::{parse_boot_facts, FloorKeeper, KeyClass, RollbackRecord, BOOT_FACTS_LEN};

pub fn boot_facts() -> Option<RollbackRecord> {
    crate::scene::get(|s| s.rollback)
}

pub const BOOT_TRAILER_KERNEL: u64 = 1;
pub const BOOT_TRAILER_LOADER: u64 = 2;

fn trailer(selector: u64) -> Option<&'static [u8]> {
    let at = usize::try_from(selector.checked_sub(1)?).ok()?;
    crate::scene::get(|s| s.trailers.get(at).copied().flatten())
}

/// The trailers of the scene's boot, answered as the kernel answers them.
pub fn mk_boot_trailer_len(selector: u64) -> i64 {
    trailer(selector).map_or(-2, |t| t.len() as i64)
}

pub fn mk_boot_trailer(selector: u64, out: &mut [u8]) -> i64 {
    match trailer(selector) {
        None => -2,
        Some(t) if out.len() < t.len() => -34,
        Some(t) => {
            out[..t.len()].copy_from_slice(t);
            t.len() as i64
        }
    }
}
