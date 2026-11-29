// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The floor of the old pair, counter 0x01000020 and base 0x01000021, read
//! once to carry it to the protected pair (NKA-2026-006). Read only, and
//! never defined: an index absent is no old floor. The old pair was defined
//! without a policy, so until the protected pair exists anyone could move
//! its floor up or down (NKA-2026-006); carrying it is no weaker than
//! reading it was. Once carried, only the loader-bound policy moves the
//! floor, and nothing reads the old pair again.

use super::floor_cmd::{floor_read, FloorRead};
use super::pair_cmd::read;
use super::submit::{send, Submit};

pub const OLD_COUNTER: u32 = 0x0100_0020;
pub const OLD_BASE: u32 = 0x0100_0021;

fn value(submit: &mut impl Submit, index: u32) -> FloorRead {
    match send(submit, &read(index)) {
        Some((r, n)) => floor_read(&r, n),
        None => FloorRead::Unreadable,
    }
}

/// The old pair's floor; `None` when either index is absent or unreadable,
/// or the base is above the counter.
pub fn old_floor(submit: &mut impl Submit) -> Option<u64> {
    let counter = match value(submit, OLD_COUNTER) {
        FloorRead::Value(c) => c,
        _ => return None,
    };
    match value(submit, OLD_BASE) {
        FloorRead::Value(b) if b <= counter => Some(counter - b),
        _ => None,
    }
}
